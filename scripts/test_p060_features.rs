// These tests compile against the benchmark copy, never the desktop binary.
use super::*;

fn word(s: &str, x: u32, y: u32) -> Word {
    Word {
        text: s.into(),
        x,
        y,
        right: x + 60,
        bottom: y + 14,
        column: None,
        conf: 91.,
        person: Some(0.875),
    }
}

#[test]
fn context_distinguishes_same_candidate() {
    let rows = vec![
        vec![word("Name:", 10, 20), word("Mira", 80, 20)],
        vec![word("mira@example.org", 80, 42)],
        vec![word("Mira", 80, 230), word("$15", 170, 230)],
        vec![word("25%", 80, 258)],
    ];
    let c = Context::new(&rows);
    let a = c.features(&[&rows[0][1]]);
    let b = c.features(&[&rows[2][0]]);
    assert_eq!((a.nearby_label, a.nearby_email, a.nearby_amount), (1, 1, 0));
    assert_eq!(
        (b.nearby_label, b.nearby_amount, b.numeric_below),
        (0, 1, 1)
    );
    assert_eq!((a.person_max, b.person_mean), (875, 875));
}

#[test]
fn position_and_scale_are_not_identifiers() {
    let mut rows = vec![vec![word("Зоря", 120, 100), word("15:30", 200, 100)]];
    let first = serde_json::to_value(Context::new(&rows).features(&[&rows[0][0]])).unwrap();
    for w in rows.iter_mut().flatten() {
        w.x = w.x * 2 + 100;
        w.right = w.right * 2 + 100;
        w.y = w.y * 2 + 30;
        w.bottom = w.bottom * 2 + 30;
    }
    let next = serde_json::to_value(Context::new(&rows).features(&[&rows[0][0]])).unwrap();
    assert_eq!(first, next);
    assert!(next.as_object().unwrap().values().all(|x| x.is_i64()));
}

#[test]
fn padding_and_mask_decision_cannot_be_model_features() {
    let mut w = word("Cobalt", 70, 30);
    w.person = None;
    let rows = vec![vec![w]];
    let a = extract(&rows, &[]);
    let masks = vec![Detection {
        kind: "name",
        tier: "high",
        value: String::new(),
        continuation: None,
        x: 66,
        y: 28,
        right: 135,
        bottom: 51,
    }];
    let b = extract(&rows, &masks);
    assert_eq!((a.len(), b.len()), (1, 1));
    assert_ne!(a[0].proposed, b[0].proposed);
    assert_eq!(a[0].features.person_mean, -1);
    assert_eq!(
        serde_json::to_value(&a[0].features).unwrap(),
        serde_json::to_value(&b[0].features).unwrap()
    );
    assert!(extract(&[], &[]).is_empty());
}
