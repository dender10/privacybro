use super::*;

fn words(text: &str, conf: f32) -> Vec<Word> {
    text.split_whitespace()
        .enumerate()
        .map(|(i, s)| Word {
            column: None,
            person: None,
            text: s.into(),
            conf,
            x: i as u32 * 40,
            y: 1,
            right: i as u32 * 40 + 35,
            bottom: 20,
        })
        .collect()
}

fn scan(text: &str) -> Vec<Detection> {
    detect(&[words(text, 90.)], 800, 21)
}

#[test]
fn repeated_mailboxes_keep_independent_confidence_and_padding() {
    let row = ["📨", "Пошта:", "тест@example.org", "or", "тест@example.org"]
        .into_iter()
        .enumerate()
        .map(|(i, text)| Word {
            column: None,
            person: None,
            text: text.into(),
            conf: if i == 2 { 64. } else { 65. },
            x: i as u32 * 50,
            y: 10,
            right: i as u32 * 50 + 45,
            bottom: 25,
        })
        .collect();
    let out = detect(&[row], 250, 30);
    let emails: Vec<_> = out
        .iter()
        .filter(|d| d.kind == "email")
        .map(|d| (d.tier, d.x, d.y, d.right, d.bottom))
        .collect();
    assert_eq!(
        emails,
        [("medium", 96, 7, 149, 28), ("high", 196, 7, 249, 28)]
    );
}

#[test]
fn corrected_tax_digits_keep_private_display_and_strong_label() {
    let row = words("ІПН: O6755501I1", 45.);
    let out = detect(&[row], 100, 21);
    assert_eq!(out.len(), 1);
    let d = &out[0];
    assert_eq!(
        (d.kind, d.tier, d.value.as_str()),
        ("tax", "high", "•••• 0111")
    );
}

#[test]
fn numeric_email_does_not_reclassify_identical_ids() {
    let out = scan(
        "Пошта: 012345678@example.org Device ID 012345678 ID-картка 012345678 Order ID 012345678",
    );
    let regions: Vec<_> = out.iter().map(|d| (d.kind, d.x, d.right)).collect();
    assert_eq!(regions, [("email", 36, 79), ("identity", 237, 278)]);
}

#[test]
fn document_labels_separate_identical_numbers() {
    for (label, value, kind) in [
        ("Passport No.", "XX123456", "passport"),
        ("Паспорт №", "КМ 123456", "passport"),
        ("ID card", "012345678", "identity"),
        ("ID-картка", "012 345 678", "identity"),
        ("ID-картка", "040 671 429", "identity"),
        ("ID-karKa", "012 345 678", "identity"),
        ("ІР-картка", "012345678", "identity"),
        ("І0-картка", "012345678", "identity"),
        ("ІО-картка", "012 345 678", "identity"),
        ("Passport", "00012345", "passport"),
        ("National ID", "123456789", "identity"),
        ("Tax ID", "0675550111", "tax"),
    ] {
        let out = scan(&format!(
            "{label} {value} Device ID 012345678 Order ID 0675550111"
        ));
        let docs: Vec<_> = out.iter().filter(|m| m.kind != "name").collect();
        assert_eq!(docs.len(), 1, "{label}");
        assert_eq!(docs[0].kind, kind);
        assert!(docs[0].value.starts_with("•••• "));
        assert_ne!(docs[0].tier, "low");
    }
    assert!(scan("Код пристрою 0675550111 Номер замовлення 123456789").is_empty());
}

#[test]
fn operational_numbers_stay_visible_even_when_they_look_like_phones() {
    for label in [
        "Track ID",
        "Truck ID",
        "Pager ID",
        "Notification ID",
        "Page ID",
        "Чек №",
    ] {
        let hits = scan(&format!("{label} 4155550183"));
        assert!(!hits.iter().any(|d| d.kind == "phone"), "{label}");
    }
    assert!(scan("Phone 4155550183").iter().any(|d| d.kind == "phone"));
}

#[test]
fn full_size_document_copies_require_a_heading_and_respect_order_labels() {
    let line = |text: &str, y| {
        text.split_whitespace()
            .enumerate()
            .map(|(i, token)| Word {
                text: token.into(),
                x: 40 * i as u32,
                right: 40 * i as u32 + 35,
                y,
                bottom: y + 16,
                column: None,
                person: None,
                conf: 92.,
            })
            .collect::<Vec<_>>()
    };
    for (header, count) in [("Copy", 2), ("Копія", 2), ("Order ID", 1), ("Notes", 1)] {
        let rows = [
            line("Passport XX123456", 0),
            line(header, 60),
            line("XX123456", 120),
            line("XX123457", 150),
        ];
        let hits = detect(&rows, 800, 200);
        assert_eq!(hits.iter().filter(|d| d.kind == "passport").count(), count);
    }
}

#[test]
fn damaged_phone_glyphs_require_a_seed() {
    for sample in [
        "+380 50 555 01 42 Телефон: @5055X0x42",
        "+1 212 555 0169 Телефон: 212555016Х",
    ] {
        let out = scan(sample);
        assert_eq!(
            out.iter()
                .filter(|m| m.kind == "phone" && m.tier == "low")
                .count(),
            1
        );
    }
    for sample in ["Телефон: @5055X0x42", "+380505550142 Packet ID @5055X0x42"] {
        assert!(!scan(sample).iter().any(|m| m.tier == "low"));
    }
}

#[test]
fn plus_tag_spans_both_words_without_eating_intro() {
    let out = scan("Send ada+ crew@example.org");
    let email = out.iter().find(|d| d.kind == "email").unwrap();
    assert_eq!((email.x, email.right), (36, 119));
}

#[test]
fn damaged_contacts_are_optional_and_independent() {
    let out = scan("ada@exampleorg ADA@example.org ada@examp1eorg ada@exampleorg");
    let mails: Vec<_> = out
        .iter()
        .filter(|m| m.kind == "email")
        .map(|m| m.tier)
        .collect();
    assert_eq!(mails, ["low", "high", "low", "low"]);
    let out = scan("+1 (202) 555-0147 and 202 55X 0147");
    assert_eq!(out.iter().filter(|d| d.kind == "phone").count(), 2);
    assert!(out
        .iter()
        .any(|d| d.kind == "phone" && d.tier == "low" && d.x == 156 && d.right == 279));
    let out = scan("+380671234567 або 06712X45X7");
    assert!(out.iter().any(|d| d.kind == "phone" && d.tier == "low"));
}

#[test]
fn contact_repeats_respect_context_and_stronger_rules() {
    for text in [
        "+12025550147 Order ID 20255501X7",
        "+12025550147 IP 202.55.50.147",
        "+12025550147 and 20255XXX47",
        "ada@example.org ada@exxzzzorg",
        "ada@exampleorg ada@examp1eorg",
    ] {
        assert!(!scan(text)
            .iter()
            .any(|d| d.tier == "low" && matches!(d.kind, "email" | "phone")));
    }
    for text in [
        "ada@example.org ada@example.net",
        "+12025550147 and +12025550148",
    ] {
        let out = scan(text);
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|m| m.tier != "low"));
    }
}

#[test]
fn identifier_column_stops_at_phone_heading() {
    let word = |s: &str, y| Word {
        column: None,
        person: None,
        text: s.into(),
        conf: 95.,
        x: 30,
        y,
        right: 140,
        bottom: y + 12,
    };
    let rows = vec![
        vec![word("Артикул", 10)],
        vec![word("2125550199", 50)],
        vec![word("2125550180", 90)],
        vec![word("Телефон", 130)],
        vec![word("2125550180", 170)],
    ];
    let hits = detect(&rows, 200, 200);
    let phones = hits
        .iter()
        .filter(|m| m.kind == "phone")
        .collect::<Vec<_>>();
    assert_eq!(phones.len(), 1);
    assert!(phones[0].y > 150);
}

#[test]
fn numeric_roles_are_local() {
    for label in [
        "Badge number",
        "Volume ID",
        "Lock code",
        "Bag tag",
        "Квиток",
        "Код проєкту",
        "Shelf number",
        "Session ID",
        "Application ID",
        "Receipt ID",
        "Номер договору",
        "Код маршруту",
        "Batch code",
    ] {
        let out = scan(&format!("{label} 4155550198 Mobile 4155550198"));
        assert_eq!(out.iter().filter(|d| d.kind == "phone").count(), 1);
    }
    assert!(scan("Receipt ID 4111111111111111")
        .iter()
        .all(|d| d.kind != "card"));
    assert!(scan("РНОКПП 1234567890").iter().any(|d| d.kind == "tax"));
    assert!(scan("ІПН +380671234567").iter().any(|d| d.kind == "phone"));
}

#[test]
fn repeated_mixed_script_and_bounds() {
    let out = scan("Пошта: Ada+1 @ example . org, ADA+1@example.org");
    assert_eq!(out.len(), 2);
    assert_eq!(
        (out[0].x, out[0].y, out[0].right, out[0].bottom),
        (36, 0, 239, 21)
    );
    // The fake words have a 5 px gap. Two 4 px margins overlap by 3 px.
    // Each match still gets its own exact box and can be toggled separately.
    assert_eq!((out[1].x, out[1].right), (236, 279));
    assert_eq!(out[1].value, "ADA+1@example.org");
}

#[test]
fn field_labels_and_split_baselines() {
    let word = |s: &str, x, y, right, person| Word {
        text: s.into(),
        x,
        y,
        right,
        bottom: y + 14,
        column: None,
        person: Some(person),
        conf: 90.,
    };
    let rows = vec![
        vec![word("Full", 10, 10, 35, 0.), word("name", 40, 10, 75, 0.)],
        vec![word("Rory", 10, 30, 45, 0.), word("Fields", 51, 30, 94, 0.)],
        vec![
            word("Привіт!", 10, 60, 62, 0.),
            word("Сьогодні", 67, 60, 135, 0.),
        ],
        vec![word("Ta", 10, 90, 25, 0.99)],
        vec![word("ra", 25, 91, 41, 0.), word("Lane", 47, 91, 84, 0.99)],
    ];
    let masks = detect(&rows, 200, 140);
    assert_eq!(masks.len(), 2);
    assert_eq!(masks[0].value, "Rory Fields");
    assert_eq!(masks[1].value, "Tara Lane");
    assert!(masks.iter().all(|m| m.tier != "low"));
}

#[test]
fn menus_initials_and_sentence_boundaries() {
    assert!(scan("File Edit View Файл Формат Пошук Вчора Поповнення").is_empty());
    assert!(scan("або @example.org").is_empty());
    assert!(scan("26.12.2026 14:30").is_empty());
    assert_eq!(scan("ФОП Савченко І.М.")[0].value, "Савченко І.М.");
    assert_eq!(scan("Андрій Бондар (Dev)")[0].value, "Андрій Бондар");
    assert_eq!(scan("Привіт, Оксано. Ось")[0].value, "Оксано.");
    assert_eq!(scan("demo@example.org_")[0].value, "demo@example.org");
}

#[test]
fn separate_windows_and_wrapped_contacts() {
    let word = |s: &str, x, y, right, bottom| Word {
        column: None,
        person: Some(0.99),
        text: s.into(),
        conf: 92.,
        x,
        y,
        right,
        bottom,
    };
    let rows = vec![
        vec![word("Файл", 5, 5, 34, 15), word("Правка", 39, 5, 90, 15)],
        vec![
            word("Тел.", 10, 30, 33, 40),
            word("+380", 38, 30, 70, 40),
            word("(67)", 74, 30, 98, 40),
            word("Статус", 160, 30, 199, 40),
        ],
        vec![word("123-45-67.", 10, 45, 80, 55)],
        vec![
            word("Пошта", 10, 70, 54, 80),
            word("demo@alpha-", 59, 70, 142, 80),
        ],
        vec![word("test.org", 10, 85, 62, 95)],
        vec![
            word("12345", 10, 105, 42, 115),
            word("67890", 160, 105, 194, 115),
        ],
    ];
    let out = detect(&rows, 220, 125);
    assert_eq!(out.len(), 2);
    assert!(out.iter().all(|m| m.continuation.is_some()));
    assert!(out[0].right < 115);
}

#[test]
fn bank_numbers_are_distinct_and_private() {
    for (text, kind, tier) in [
        ("4111 1111 1111 1111", "card", "high"),
        ("Картка: 4111-1111-1111-1112", "card", "medium"),
        ("Card: 378282246310005", "card", "high"),
        ("IBAN: UA62 0000 0000 0000 0000 0000 0000 1", "iban", "high"),
        ("UA 62 000000 00000 0000 0000 0000 02", "iban", "medium"),
        ("GB75 TEST 0000 0000 0000 01", "iban", "high"),
        ("ua620000000000000000000000001", "iban", "high"),
    ] {
        let out = scan(text);
        assert_eq!(out.len(), 1, "{text}: {out:?}");
        assert_eq!((out[0].kind, out[0].tier), (kind, tier), "{text}");
        assert!(out[0].value.starts_with("•••• "));
        assert_eq!(out[0].value.chars().count(), 9);
        assert_eq!(
            out[0].right,
            (text.split_whitespace().count() as u32 - 1) * 40 + 38
        );
    }
    for text in [
        "ID: 4111111111111111",
        "4111111111111111@example.org",
        "192.168.100.123",
        "+380 (67) 123-45-67",
        "Order 1234567890123456",
        "**** **** **** 1234",
    ] {
        assert!(
            !scan(text).iter().any(|m| matches!(m.kind, "card" | "iban")),
            "{text}"
        );
    }
    let out = scan("4111111111111111 and 4111111111111111 +380671234567");
    assert_eq!(
        out.iter().map(|m| m.kind).collect::<Vec<_>>(),
        ["card", "card", "phone"]
    );
}

#[test]
fn tax_street_and_split_iban() {
    for label in ["ІПН:", "РНОКПП:", "Tax ID:", "ІПН (РНОКПП):"] {
        let m = scan(&format!("{label} 0000000001"));
        assert_eq!(m.len(), 1, "{label}");
        assert_eq!(m[0].kind, "tax");
        assert_eq!(m[0].value, "•••• 0001");
    }
    assert_eq!(scan("Телефон: 0671234567")[0].kind, "phone");
    let row = scan("ІПН ФОП Гончар: 0000000001 Телефон: 0671234567");
    assert!(row.iter().any(|d| d.kind == "tax"));
    assert_eq!(row.iter().filter(|d| d.kind == "phone").count(), 1);
    assert!(scan("вул. Івана Петренка, 35").is_empty());
    assert_eq!(scan("Дзвонив Андрію, сьогодні")[0].value, "Андрію,");
    let mut words = serde_json::from_str::<Vec<Vec<Word>>>(
        r#"[
      [{"text":"UA62000000000000000","conf":90,"x":40,"y":10,"right":192,"bottom":22}],
      [{"text":"0000000001","conf":90,"x":40,"y":28,"right":120,"bottom":40}]
    ]"#,
    )
    .unwrap();
    let m = detect(&words, 400, 80);
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].kind, "iban");
    assert_eq!(m[0].continuation.as_ref().unwrap().right, 123);
    words[1][0].x = 230;
    words[1][0].right = 310;
    assert!(!detect(&words, 400, 80)
        .iter()
        .any(|m| m.continuation.is_some()));
}

#[test]
fn classification_by_label_and_layout() {
    for (label, kind) in [
        ("Tax ID", "tax"),
        ("РНОКПП", "tax"),
        ("Мобільний", "phone"),
        ("Phone", "phone"),
    ] {
        let masks = scan(&format!("{label}: 0671234567"));
        assert_eq!(masks.len(), 1, "{label}");
        assert_eq!(masks[0].kind, kind);
    }
    for label in [
        "Order ID",
        "Номер замовлення",
        "Tracking number",
        "Default gateway",
        "IP-адреса",
    ] {
        assert!(
            scan(&format!("{label}: 0671234567"))
                .iter()
                .all(|m| m.kind != "phone"),
            "{label}"
        );
    }
    let m = scan("ІПН: 0671234567 Телефон: 0671234567");
    assert_eq!(
        m.iter().map(|m| m.kind).collect::<Vec<_>>(),
        ["tax", "phone"]
    );
    let w = |text: &str, x, y, right| Word {
        text: text.into(),
        x,
        y,
        right,
        bottom: y + 14,
        conf: 92.,
        column: None,
        person: Some(0.),
    };
    let rows = vec![
        vec![
            w("Default", 10, 10, 60),
            w("gateway", 65, 10, 130),
            w("192.000002123", 620, 10, 770),
        ],
        vec![
            w("Order", 10, 40, 60),
            w("ID", 64, 40, 80),
            w("4111111111111111", 620, 40, 770),
        ],
        vec![w("Tax", 10, 70, 40), w("ID", 43, 70, 60)],
        vec![w("0671234567", 10, 94, 100), w("0671234567", 340, 94, 430)],
        vec![w("ІВАМ", 10, 135, 58), w("отримувача", 66, 135, 154)],
        vec![
            w("UA62", 10, 161, 46),
            w("0000", 52, 161, 88),
            w("00000", 94, 161, 132),
            w("0000", 138, 161, 180),
            w("00000", 186, 161, 224),
            w("0000", 230, 161, 268),
            w("00001", 274, 161, 311),
        ],
        vec![w("Full", 10, 205, 40), w("name", 45, 205, 90)],
        vec![w("Kai", 210, 205, 240), w("Blake", 246, 205, 280)],
    ];
    let out = detect(&rows, 800, 300);
    assert_eq!(
        out.iter().map(|m| m.kind).collect::<Vec<_>>(),
        ["tax", "phone", "iban", "name"],
        "{out:?}"
    );
    assert_eq!(out[2].right, 314);
    assert_eq!(out[2].value, "•••• 0001");
    assert_ne!(out[3].tier, "low");
}

#[test]
fn email_neighbours() {
    let word = |s: &str, x, right, y| Word {
        text: s.into(),
        x,
        y,
        right,
        bottom: y + 12,
        conf: 91.,
        column: None,
        person: None,
    };
    let rows = vec![
        vec![
            word("first", 10, 45, 10),
            word("last@example.org", 46, 151, 10),
        ],
        vec![
            word("email", 10, 45, 40),
            word("bob@example.org", 46, 151, 40),
        ],
        vec![
            word("Send", 10, 45, 70),
            word("bob@example.org", 51, 160, 70),
        ],
        vec![word("pat@studio-", 10, 96, 100)],
        vec![word("team.example.org?", 10, 133, 118)],
    ];
    let out = detect(&rows, 250, 180);
    let emails: Vec<_> = out.iter().filter(|m| m.kind == "email").collect();
    assert_eq!(emails.len(), 4);
    assert_eq!(emails[0].x, 6);
    assert_eq!(emails[1].x, 42);
    assert_eq!(emails[2].x, 47);
    assert_eq!(emails[3].value, "pat@studio-team.example.org");
    assert!(emails[3].continuation.is_some());
}

#[test]
fn separate_blocks_and_order_cells() {
    let word = |text: &str, x, y, right| Word {
        text: text.into(),
        x,
        y,
        right,
        bottom: y + 14,
        conf: 95.,
        column: None,
        person: Some(0.),
    };
    let mut cell = word("", 333, 140, 445);
    cell.column = Some("order".into());
    let rows = vec![
        vec![word("Name", 15, 10, 50)],
        vec![word("Robin", 490, 10, 530), word("Stone", 535, 10, 575)],
        vec![word("Tax", 15, 40, 37), word("ID", 40, 40, 59)],
        vec![word("0000000029", 480, 41, 580)],
        vec![word("Tracking", 15, 72, 80), word("number", 85, 72, 140)],
        vec![word("4012888888881881", 480, 72, 630)],
        vec![word("Order", 15, 105, 60), word("ID", 65, 105, 90)],
        vec![word("note", 150, 105, 180)],
        vec![word("0671234567", 480, 105, 580)],
        vec![word("0671234567", 155, 140, 250)],
        vec![word("0671234567", 335, 140, 442)],
        vec![cell],
        vec![
            word("Контактна", 10, 173, 92),
            word("особа:", 95, 173, 144),
            word("Ярина", 150, 173, 211),
            word("Лісна", 215, 173, 250),
        ],
        vec![word("Номер", 15, 203, 64), word("замовлення", 67, 203, 153)],
        vec![word("0671234567", 30, 250, 140)],
    ];
    let masks = detect(&rows, 740, 290);
    assert_eq!(
        masks.iter().map(|m| m.kind).collect::<Vec<_>>(),
        ["name", "tax", "phone", "phone", "name"],
        "{masks:?}"
    );
    assert_eq!(masks[3].x, 151);
    assert!(scan("ШН ФОП Лісна: 0000000001")
        .iter()
        .any(|m| m.kind == "tax"));
}

#[test]
fn card_digit_fragments() {
    let mut words = serde_json::from_str::<Vec<Vec<Word>>>(
        r#"[
        [{"text":"411","conf":80,"x":20,"y":10,"right":55,"bottom":28},
         {"text":"1111111111111","conf":80,"x":58,"y":10,"right":202,"bottom":28}]
    ]"#,
    )
    .unwrap();
    let out = detect(&words, 300, 90);
    assert_eq!(out.len(), 1);
    assert_eq!((out[0].kind, out[0].x, out[0].right), ("card", 17, 205));
    words[0][1].x = 85;
    assert!(!detect(&words, 300, 90)
        .iter()
        .any(|d| d.kind == "card" && d.x < 55));
}

#[test]
fn names_without_model() {
    for text in [
        "Name: Jane O'Neil",
        "ПІБ: Мар’яна Ковальчук",
        "Олена Коваленко",
        "Іван Петренко Олексійович",
        "John Smith",
    ] {
        let out = scan(text);
        assert_eq!(out.len(), 1, "{text}");
        assert_eq!(out[0].kind, "name");
        assert_ne!(out[0].tier, "low");
        assert_eq!(out[0].value, text.split(": ").last().unwrap());
    }
    assert!(scan("Customer Support Account Settings Контактні дані").is_empty());
    let out = scan("Jane Morgan and jane morgan");
    assert_eq!(out.len(), 2);
    assert_ne!(out[0].x, out[1].x);
}

#[test]
fn ip_boundaries_and_phone_coverage() {
    for v in [
        "192.168.100.123:8000",
        "IP: 192. 168. 100. 123",
        "10.100.200.201/24",
        "Адреса: 203 . 0 . 113 . 222",
        "IP=192.168.1O0.123",
    ] {
        assert!(scan(v).is_empty(), "{v}");
    }
    for v in [
        "+380 67 123 45 67",
        "+380 (67) 123‑45‑67",
        "+380(67)12345O7",
        "(202) 555-0147",
    ] {
        let out = scan(v);
        assert_eq!(out.len(), 1, "{v}");
        assert_eq!(out[0].value, v);
        assert_eq!(
            out[0].right,
            (v.split_whitespace().count() as u32 - 1) * 40 + 39
        );
    }
    let out = scan("IP: 192.168.120.100 067 123 45 67");
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].value, "067 123 45 67");
    let words = serde_json::from_str::<Vec<Vec<Word>>>(
        r#"[
      [{"text":"+380","conf":90,"x":12,"y":10,"right":45,"bottom":20},
       {"text":"671234","conf":90,"x":50,"y":10,"right":100,"bottom":20}],
      [{"text":"567","conf":90,"x":12,"y":24,"right":38,"bottom":34}]
    ]"#,
    )
    .unwrap();
    let out = detect(&words, 150, 80);
    assert_eq!(out.len(), 1);
    assert!(out[0].continuation.as_ref().unwrap().right >= 38);
}

#[test]
fn phones_and_tiers() {
    let out = scan("Телефон: +380 (67) 123-45-67 or 0671234567 / ID: 123456789");
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].value, "+380 (67) 123-45-67");
    assert_eq!(out[1].tier, "high");
    assert_eq!(out[2].tier, "low");
    assert_eq!(scan("(202) 555-0147")[0].tier, "medium");
}

#[test]
fn wraps_only_nearby_fragments() {
    let word = |s: &str, x, y| Word {
        column: None,
        person: None,
        text: s.into(),
        conf: 90.,
        x,
        y,
        right: x + 80,
        bottom: y + 10,
    };
    let tagged = detect(
        &[
            vec![word("office+", 10, 10)],
            vec![word("support@example.org", 10, 24)],
        ],
        300,
        100,
    );
    assert_eq!(tagged.len(), 1);
    assert!(tagged[0].continuation.is_some());
    let separated = detect(
        &[
            vec![word("office+", 10, 10)],
            vec![word("support@example.org", 160, 24)],
        ],
        300,
        100,
    );
    assert_eq!(separated.len(), 1);
    assert!(separated[0].continuation.is_none());
    for (a, b) in [("ada@", "example.org"), ("ada@tool-", "box.org")] {
        let out = detect(&[vec![word(a, 10, 10)], vec![word(b, 10, 24)]], 300, 100);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].continuation.as_ref().unwrap().y, 23);
        assert!(detect(&[vec![word(a, 10, 10)], vec![word(b, 160, 24)]], 300, 100).is_empty());
    }
    assert!(scan("2026-12-25 14:30").is_empty());
    assert!(scan("192.168.100.123").is_empty());
    assert_eq!(scan("ada@example.org. Next")[0].value, "ada@example.org");
}

#[test]
fn no_phone_inside_email_or_short_dates() {
    assert_eq!(scan("1234567890@example.org").len(), 1);
    assert!(scan("2027-04-12 meeting at 10:00").is_empty());
}

#[test]
fn screenshot_confidence_is_local_to_each_occurrence() {
    for (label, personal, value, kind) in [
        ("Print job", "Phone", "415-555-0128", "phone"),
        ("Merchant", "Card", "4242 4242 4242 4242", "card"),
        ("Номер партії", "Телефон", "067 555 01 73", "phone"),
    ] {
        let input = format!("{label}: {value}; {personal}: {value}");
        let masks = scan(&input);
        let matched: Vec<_> = masks.iter().filter(|m| m.kind == kind).collect();
        assert_eq!(matched.len(), 2);
        assert_eq!(matched[0].tier, "low");
        assert_ne!(matched[1].tier, "low");
        assert!(matched[0].right <= matched[1].x);
    }
    assert_ne!(
        scan("Shift leader · 412-555-0117")
            .iter()
            .find(|m| m.kind == "phone")
            .unwrap()
            .tier,
        "low"
    );
}

#[test]
fn screenshot_name_particles_require_a_contiguous_surname() {
    for value in [
        "Ida van der Veen",
        "Asha bint Jabril Al-Sayed",
        "R. J. da Costa",
    ] {
        let masks = scan(&format!("Name: {value}"));
        assert!(masks
            .iter()
            .any(|d| d.kind == "name" && d.value == value && d.tier != "low"));
    }
    let mut row = words("Name: Ida van der Veen", 95.);
    row[4].x += 180;
    row[4].right += 180;
    assert!(detect(&[row], 800, 21)
        .iter()
        .all(|d| d.right < 200 || d.x > 200));
}

#[test]
fn screenshot_document_roles_preserve_private_display() {
    for (line, kind) in [
        ("Taxpayer identification number 3481 2093 15", "tax"),
        ("National ID (as printed) is 002345678", "identity"),
        ("123456789 — номер ID-картки", "identity"),
    ] {
        let masks = scan(line);
        let found = masks.iter().find(|d| d.kind == kind).unwrap();
        assert!(found.value.starts_with("•••• "));
        assert_ne!(found.tier, "low");
    }
}

fn positioned(text: &str, dx: u32, dy: u32) -> Vec<Word> {
    let mut row = words(text, 94.);
    for word in &mut row {
        word.x += dx;
        word.right += dx;
        word.y += dy;
        word.bottom += dy;
    }
    row
}

#[test]
fn centered_caption_follows_grouped_value_but_stops_at_intervening_row() {
    let value = positioned("202 555 01 87", 12, 52);
    let mut rows = vec![positioned("Ticket reference", 52, 0), value.clone()];
    assert_eq!(
        context::Context::new(&rows).above_value(&value),
        Field::Reference
    );
    rows.push(positioned("Status", 80, 25));
    assert_eq!(
        context::Context::new(&rows).above_value(&value),
        Field::Unknown
    );
}

#[test]
fn offset_side_label_cannot_jump_over_a_cell() {
    let value = positioned("3481209315", 200, 11);
    let mut rows = vec![positioned("Tax ID", 0, 0), value.clone()];
    assert_eq!(
        context::Context::new(&rows).field(&[], "", &value[0]),
        Field::Tax
    );
    assert!(detect(&rows, 300, 80)
        .iter()
        .any(|d| d.kind == "tax" && d.tier != "low"));
    rows.push(positioned("Other", 110, 5));
    assert_eq!(
        context::Context::new(&rows).field(&[], "", &value[0]),
        Field::Unknown
    );
}

#[test]
fn ink_padding_tracks_type_size_without_following_neighbours() {
    let mut masks = scan("Phone: 2025550187");
    assert_eq!(masks.len(), 1);
    let mask = &mut masks[0];
    mask.x = 35;
    mask.y = 10;
    mask.right = 80;
    mask.bottom = 57;
    mask.continuation = Some(Continuation {
        x: 35,
        y: 60,
        right: 80,
        bottom: 85,
    });
    cover_ink(
        &mut masks,
        &[
            [40, 15, 75, 51, 40, 8, 84, 51],
            [40, 62, 75, 81, 34, 62, 75, 89],
            [81, 15, 110, 51, 80, 15, 115, 51],
        ],
        120,
        89,
    );
    let d = &masks[0];
    assert_eq!((d.x, d.y, d.right, d.bottom), (35, 5, 87, 57));
    let part = d.continuation.as_ref().unwrap();
    assert_eq!((part.x, part.y, part.right, part.bottom), (33, 60, 80, 89));
}

#[test]
fn small_vertical_overlap_cannot_bridge_separate_panels() {
    let label = positioned("Tax ID", 0, 0);
    let distant = positioned("20255501X7", 620, 12);
    let rows = [
        label,
        distant.clone(),
        positioned("Phone: 2025550187", 580, 120),
    ];
    assert_eq!(
        context::Context::new(&rows).field(&[], "", &distant[0]),
        Field::Unknown
    );
    assert!(detect(&rows, 800, 200)
        .iter()
        .any(|m| m.kind == "phone" && m.tier == "low" && m.x > 600));
}

#[test]
fn captions_resolve_reversed_fields_without_crossing_other_values() {
    let rows = [
        positioned("007654321", 50, 0),
        positioned("National ID", 50, 34),
        positioned("9988776655", 200, 0),
        positioned("Server count", 200, 34),
        positioned("4155550198", 10, 110),
        positioned("Sensor offset", 390, 110),
        positioned("Phone", 10, 200),
        positioned("4155550198", 10, 235),
    ];
    let masks = detect(&rows, 700, 300);
    assert_eq!(
        masks.iter().map(|d| d.kind).collect::<Vec<_>>(),
        ["identity", "phone"]
    );
    assert!(masks[1].y > 200);
    let blocked = [
        positioned("Sensor count", 0, 0),
        positioned("Other", 0, 25),
        positioned("4155550165", 0, 50),
    ];
    assert!(detect(&blocked, 500, 100).iter().any(|m| m.kind == "phone"));
}

#[test]
fn international_fields_keep_the_whole_name_and_stop_at_gutters() {
    for name in [
        "DUMITRU, Lia Ana",
        "Áine Óg",
        "Nadir Ali оглу",
        "María dos Reis",
    ] {
        let rows = [positioned("display_name", 0, 0), positioned(name, 0, 34)];
        assert!(detect(&rows, 600, 90)
            .iter()
            .any(|d| d.kind == "name" && d.value == name && d.tier != "low"));
    }
    let mut row = positioned("Yumi Sat0", 0, 34);
    for w in &mut row {
        w.person = Some(0.98);
    }
    let rows = [positioned("profile.full_name", 0, 0), row.clone()];
    assert!(detect(&rows, 600, 90)
        .iter()
        .any(|d| d.kind == "name" && d.right > 75));
    row[1].x += 200;
    row[1].right += 200;
    assert!(detect(&[row], 600, 90)
        .iter()
        .all(|d| d.x > 200 || d.right < 200));
}
