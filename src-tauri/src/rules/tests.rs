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

mod performance_tables {
    use super::*;

    fn cell(text: &str, x: u32, right: u32, y: u32) -> Word {
        Word {
            text: text.into(),
            conf: 90.,
            column: None,
            person: None,
            x,
            right,
            y,
            bottom: y + 14,
        }
    }

    fn table() -> Vec<Vec<Word>> {
        vec![
            vec![
                cell("12%", 370, 400, 100),
                cell("7%", 480, 500, 100),
                cell("0%", 580, 600, 100),
            ],
            vec![cell("Name", 10, 48, 130)],
            // The layout can reach the detector in column order.
            vec![cell("0", 540, 550, 410), cell("MB/s", 555, 600, 410)],
            vec![cell("5", 540, 550, 200), cell("МБ/с", 555, 600, 200)],
        ]
    }

    #[test]
    fn performance_table_controls_are_not_people() {
        let mut rows = table();
        let mut heading = cell("Utilities", 10, 95, 160);
        heading.person = Some(0.999);
        rows.push(vec![heading, cell("(27)", 100, 130, 160)]);
        let mut toggle = cell("Compact", 36, 96, 467);
        toggle.person = Some(0.92);
        let mut icon = cell("7", 3, 30, 460);
        icon.bottom = 485;
        rows.push(vec![icon, toggle]);
        assert!(detect(&rows, 720, 520).is_empty());
        rows.drain(..4);
        assert_eq!(
            detect(&rows, 720, 520)
                .iter()
                .filter(|d| d.kind == "name")
                .count(),
            2
        );
    }

    #[test]
    fn performance_table_keeps_personal_data() {
        let mut rows = table();
        let mut name = cell("Anna", 10, 58, 160);
        name.person = Some(0.99);
        rows.push(vec![name, cell("(3)", 63, 90, 160)]);
        rows.push(vec![
            cell("Phone:", 348, 400, 285),
            cell("1876566", 427, 500, 285),
            cell("45", 523, 542, 285),
            cell("MB/s", 547, 600, 285),
        ]);
        rows.push(vec![
            cell("+12025550123", 385, 500, 330),
            cell("MB/s", 506, 550, 330),
        ]);
        let hits = detect(&rows, 720, 520);
        assert!(hits
            .iter()
            .any(|d| d.kind == "name" && d.y <= 160 && d.bottom >= 174));
        for y in [285, 330] {
            assert!(
                hits.iter()
                    .any(|d| d.kind == "phone" && d.y <= y && d.bottom >= y + 14),
                "missing phone at y={y}"
            );
        }
    }

    #[test]
    fn only_suppress_weak_numbers_split_across_aligned_metric_columns() {
        let mut rows = table();
        rows.push(vec![
            cell("1876566", 427, 500, 260),
            cell("45", 523, 542, 260),
            cell("MB/s", 547, 600, 260),
        ]);
        assert!(detect(&rows, 720, 520).is_empty());
        let standalone = detect(&rows[4..], 720, 520);
        assert!(standalone
            .iter()
            .any(|d| d.kind == "phone" && d.tier == "low"));
        rows[4][2].right -= 12;
        assert!(detect(&rows, 720, 520).iter().any(|d| d.kind == "phone"));
    }
}

mod interface_roles {
    use super::*;

    fn token(s: &str, x: u32, y: u32, score: f32) -> Word {
        Word {
            text: s.into(),
            x,
            y,
            right: x + 7 * s.chars().count() as u32,
            bottom: y + 14,
            column: None,
            person: Some(score),
            conf: 96.,
        }
    }

    fn name_at(rows: &[Vec<Word>], x: u32, y: u32) -> bool {
        detect(rows, 960, 540)
            .iter()
            .any(|m| m.kind == "name" && m.x <= x && m.right > x && m.y <= y && m.bottom >= y + 14)
    }

    #[test]
    fn role_comes_from_layout_not_a_word_blacklist() {
        let mut rows = vec![
            vec![token("Hour", 30, 50, 0.)],
            vec![token("Juno", 250, 50, 0.99)],
            vec![token("Gate", 520, 50, 0.)],
        ];
        assert!(name_at(&rows, 250, 50));
        for y in [100, 150, 200, 250] {
            rows.push(vec![token("11:45", 30, y, 0.)]);
            rows.push(vec![token("B7", 520, y, 0.)]);
            rows.push(vec![token("R5", 250, y, 0.)]);
        }
        rows.reverse();
        assert!(!name_at(&rows, 250, 50));
        assert!(name_at(
            &[vec![
                token("Patient:", 8, 22, 0.),
                token("Juno", 72, 22, 0.99)
            ]],
            72,
            22
        ));
        // A person's name inside a scheduled row stays eligible.
        rows.push(vec![
            token("11:57", 30, 300, 0.),
            token("Juno", 250, 300, 0.99),
        ]);
        assert!(name_at(&rows, 250, 300));
    }

    #[test]
    fn repeated_names_need_stronger_evidence_than_repetition_alone() {
        let mut rows = vec![];
        for y in [115, 235, 355] {
            rows.push(vec![token("Zahira", 30, y, 0.99)]);
        }
        assert!(name_at(&rows, 30, 235));
        for y in [115, 235, 355] {
            for x in [330, 630] {
                rows.push(vec![token("Zahira", x, y, 0.99)]);
            }
        }
        // Participant headers and mailboxes override apparent badge geometry.
        rows.push(vec![token("Participant", 30, 70, 0.)]);
        rows.push(vec![token("test@example.org", 735, 235, 0.)]);
        assert!(name_at(&rows, 30, 115));
        assert!(name_at(&rows, 630, 235));
    }

    #[test]
    fn high_score_badges_do_not_seed_lowercase_repeats() {
        let mut rows = vec![];
        for y in [90, 235] {
            for x in [45, 345, 645] {
                rows.push(vec![token("Planning", x, y, 0.998)]);
            }
        }
        rows.push(vec![token("planning", 40, 450, 0.01)]);
        assert!(!name_at(&rows, 45, 90));
        assert!(!name_at(&rows, 40, 450));
        rows.push(vec![
            token("Yara", 45, 125, 0.99),
            token("Haddad", 82, 125, 0.99),
        ]);
        rows.push(vec![token("1/5", 55, 165, 0.)]);
        assert!(name_at(&rows, 45, 125));
    }

    #[test]
    fn review_count_needs_both_currency_and_a_rating() {
        let is_price = |t: &str| {
            let words = words(t, 90.);
            let line = OcrLine::from_words(&words);
            metrics::price_and_rating(&line, 0..line.text.len())
        };
        assert!(is_price("€79,95 4,8 (315)"));
        assert!(!is_price("7995 4.8 (315)"));
        assert!(!is_price("$79.95 48 (315)"));
        assert!(!is_price("$79.95 4.8 315"));
        assert!(scan("Tel: +380 67 555 0123")
            .iter()
            .any(|m| m.kind == "phone"));
    }
}

mod browser_context {
    use super::*;

    fn line(text: &str, start: u32, y: u32, score: f32) -> Vec<Word> {
        let mut x = start;
        text.split_whitespace()
            .map(|s| {
                let left = x;
                x += 8 * s.chars().count() as u32 + 6;
                Word {
                    column: None,
                    person: Some(score),
                    text: s.into(),
                    conf: 92.,
                    x: left,
                    y,
                    right: x - 6,
                    bottom: y + 16,
                }
            })
            .collect()
    }
    fn detect_page(rows: &[Vec<Word>]) -> Vec<Detection> {
        detect(rows, 1200, 760)
    }

    #[test]
    fn acronyms_in_controls_do_not_seed_repeats() {
        for caption in [
            "Режим ШІ",
            "Огляд від ШІ",
            "AI Mode",
            "CPU Overview",
            "Режим VR",
        ] {
            let rows = [line(caption, 100, 160, 0.99), line(caption, 100, 310, 0.99)];
            assert!(detect_page(&rows).is_empty(), "unexpected control mask");
        }
        let author = detect_page(&[line("Overview by SAM", 20, 100, 0.99)]);
        assert!(author.iter().any(|d| d.kind == "name" && d.right > 132));
        let contact = detect_page(&[line("From: LI", 20, 100, 0.99)]);
        assert!(contact.iter().any(|d| d.kind == "name" && d.tier != "low"));
    }

    #[test]
    fn toolbar_actions_need_window_controls() {
        let row = line("Ask Aurora", 875, 10, 0.99);
        assert!(!detect_page(std::slice::from_ref(&row)).is_empty());
        let controls = [
            row,
            line("−", 1040, 12, 0.),
            line("□", 1090, 10, 0.),
            line("×", 1140, 12, 0.),
        ];
        assert!(detect_page(&controls).is_empty());
        let mut lookup = controls.clone();
        lookup[0] = line("Ask Soraya Patel", 875, 10, 0.99);
        assert!(detect_page(&lookup)
            .iter()
            .any(|m| m.kind == "name" && m.x <= lookup[0][1].x && m.right >= lookup[0][2].right));
        assert!(detect_page(&[
            line("Anna Müller", 875, 10, 0.99),
            line("− □ ×", 1040, 10, 0.)
        ])
        .iter()
        .any(|m| m.kind == "name"));
    }

    #[test]
    fn social_handles_keep_account_mail_distinct() {
        let rows = [
            line("@example_reader 3 hours ago", 30, 60, 0.),
            line("@літо-123 2 години тому", 30, 110, 0.),
            line("Author: @garden.news", 30, 160, 0.),
            line("test@example.org", 30, 220, 0.),
            line("https://social.example/@test", 30, 260, 0.),
            line("Sample @example.org", 30, 300, 0.),
            line("Noted @someone", 30, 340, 0.),
        ];
        let found = detect_page(&rows);
        assert_eq!(
            found
                .iter()
                .filter(|m| m.kind == "handle" && m.tier == "medium")
                .count(),
            3
        );
        assert_eq!(
            found
                .iter()
                .filter(|m| m.kind == "handle" && m.tier == "low")
                .count(),
            1
        );
        assert!(found
            .iter()
            .any(|m| m.kind == "email" && m.y < 220 && m.bottom > 234));
    }

    #[test]
    fn chat_identifiers_are_not_phone_numbers() {
        let found = detect_page(&[
            line("chat.example/app/#-1001234567890", 50, 45, 0.),
            line("Phone: +380675550123", 50, 110, 0.),
        ]);
        assert!(found
            .iter()
            .any(|d| d.kind == "linkId" && d.y < 45 && d.bottom > 60));
        assert!(found
            .iter()
            .any(|d| d.kind == "phone" && d.tier == "high" && d.y < 110 && d.bottom > 124));
    }

    #[test]
    fn overlapping_ocr_crops_keep_the_full_name() {
        let rows = [
            line("Nord", 45, 102, 0.99),
            line("Nordström", 52, 100, 0.99),
            line("Amara", 200, 101, 0.99),
        ];
        let found = detect_page(&rows);
        assert_eq!(found.len(), 2);
        assert!(found
            .iter()
            .any(|d| d.x <= 42 && d.right >= 127 && d.tier != "low"));
    }

    #[test]
    fn publication_credits_keep_their_protection() {
        let rows = [
            line("Weekend cycling guide", 450, 100, 0.),
            line("Robin Park", 450, 127, 0.99),
            line("256 views 2 days ago", 450, 152, 0.),
        ];
        let found = detect_page(&rows);
        assert!(found.iter().any(|d| d.kind == "credit" && d.tier == "high"));
        let plain = detect_page(&rows[1..2]);
        assert!(plain.iter().any(|d| d.kind == "name" && d.tier == "high"));
    }

    #[test]
    fn product_ratings_require_repetition_and_preserve_identity_cues() {
        let mut rows = Vec::new();
        for x in [45, 345, 645] {
            rows.push(line("4.8 (582)", x, 172, 0.));
        }
        rows.push(line("Ocean Mist", 45, 145, 0.98));
        rows.push(line("Anna Berg", 345, 145, 0.98));
        rows.push(line("Soraya Patel", 645, 145, 0.98));
        rows.push(line("Author", 645, 115, 0.));
        let out = detect_page(&rows);
        let covered = |x| {
            out.iter()
                .any(|d| d.kind == "name" && d.x <= x && d.right > x && d.tier != "low")
        };
        assert!(!covered(45));
        assert!(covered(345) && covered(645));
        assert!(detect_page(&[rows[0].clone(), rows[3].clone()])
            .iter()
            .any(|d| d.kind == "name"));
    }

    #[test]
    fn menu_units_do_not_cancel_a_contact_or_a_name_field() {
        let mut rows = vec![
            line("Fresh Mint", 60, 100, 0.95),
            line("160 ml", 60, 128, 0.),
            line("Mirjam", 60, 240, 0.96),
            line("220 ml", 60, 268, 0.),
            line("mirjam@example.org", 310, 240, 0.),
        ];
        let out = detect_page(&rows);
        assert!(out.iter().any(|d| d.kind == "email"));
        assert!(out.iter().any(|d| d.kind == "name" && d.y > 200));
        assert!(!out.iter().any(|d| d.kind == "name" && d.y < 200));
        rows.push(line("Customer", 60, 70, 0.));
        assert!(detect_page(&rows)
            .iter()
            .any(|d| d.kind == "name" && d.y < 150 && d.bottom > 100));
    }

    #[test]
    fn repeated_transfer_states_need_bytes_and_a_separator() {
        for (unit, expected) in [("GB", false), ("visits", true)] {
            let rows = [130, 200, 270].map(|y| line(&format!("42 {unit} • Finished"), 30, y, 0.99));
            assert_eq!(
                detect_page(&rows)
                    .iter()
                    .any(|d| d.kind == "name" && d.right > 130),
                expected
            );
        }
    }

    #[test]
    fn overlapping_mode_boxes_and_missing_controls() {
        let mut row = line("Режим VR", 50, 230, 0.99);
        row[0].right = row[1].x + 8;
        assert!(detect_page(&[row]).is_empty());
        let mut rows = vec![line("Ask Nova", 850, 15, 0.99), line("×", 1100, 15, 0.)];
        assert!(!detect_page(&rows).is_empty());
        rows.push(line("docs.example/view", 120, 65, 0.));
        assert!(detect_page(&rows).is_empty());
    }

    #[test]
    fn numeric_series_needs_both_regular_steps_and_comment_context() {
        for (s, expected) in [
            ("#0149 16 25 36 49", false),
            ("// 14 22 30 38 46", false),
            ("// 04 12 20 28 36", true),
            ("#0149 16 25 34 49", true),
            ("0149 16 25 36 49", true),
            ("Phone: 0149 16 25 36 49", true),
        ] {
            assert_eq!(
                detect_page(&[line(s, 50, 60, 0.)])
                    .iter()
                    .any(|d| d.kind == "phone"),
                expected
            );
        }
    }

    #[test]
    fn update_time_alone_does_not_hide_an_author() {
        let mut rows = vec![
            line("Soraya", 350, 210, 0.98),
            line("Updated 3 hours ago", 700, 210, 0.),
        ];
        assert!(detect_page(&rows).iter().any(|d| d.kind == "name"));
        rows.push(line("Science", 490, 210, 0.95));
        rows.push(line("2 answers", 350, 268, 0.));
        assert!(!detect_page(&rows).iter().any(|d| d.kind == "name"));
        rows.push(line("Participant", 350, 180, 0.));
        assert!(detect_page(&rows)
            .iter()
            .any(|d| d.kind == "name" && d.x <= 350 && d.right > 350));
    }

    #[test]
    fn repeated_area_codes_are_not_catalog_ratings() {
        let mut rows = Vec::new();
        for (x, name) in [(50, "Zoya Rana"), (380, "Keiko Mori"), (710, "Ravi Nath")] {
            rows.push(line(name, x, 100, 0.98));
            rows.push(line("+380 (00) 123-45-67", x, 142, 0.));
        }
        let found = detect_page(&rows);
        assert_eq!(found.iter().filter(|m| m.kind == "name").count(), 3);
        assert_eq!(found.iter().filter(|m| m.kind == "phone").count(), 3);
    }

    #[test]
    fn account_context_preserves_digit_heavy_handles() {
        let rows = [
            line("User: @1234x5678", 40, 60, 0.),
            line("@1234x5678 2 hours ago", 40, 120, 0.),
            line("Phone: @1234x5678", 40, 180, 0.),
        ];
        let found = detect_page(&rows);
        assert_eq!(
            found
                .iter()
                .filter(|m| m.kind == "handle" && m.tier == "medium")
                .count(),
            2
        );
        assert!(!found.iter().any(|m| m.y > 160));
    }

    #[test]
    fn stacked_contact_takes_priority_over_price_like_metadata() {
        let mut rows = vec![
            line("Elif Deniz", 55, 120, 0.99),
            line("elif@example.org", 55, 147, 0.),
        ];
        for x in [55, 355, 655] {
            rows.push(line("4.2 (48)", x, 174, 0.));
        }
        let out = detect_page(&rows);
        assert!(out
            .iter()
            .any(|m| m.kind == "name" && m.x <= 55 && m.tier == "high"));
        assert!(out.iter().any(|m| m.kind == "email"));
    }

    #[test]
    fn repeated_title_requires_an_address_and_navigation() {
        let mut rows = vec![
            line("Harbor", 36, 14, 0.99),
            line("Harbor", 42, 110, 0.99),
            line("Home", 260, 110, 0.),
            line("Explore", 350, 110, 0.),
        ];
        let named = |rows: &[Vec<Word>]| {
            detect_page(rows)
                .iter()
                .filter(|m| m.kind == "name" && m.x < 80)
                .count()
        };
        assert_eq!(named(&rows), 2);
        rows.push(line("guide.example/explore", 200, 62, 0.));
        assert_eq!(named(&rows), 0);
        rows.push(line("hello@example.org", 540, 110, 0.));
        assert!(named(&rows) >= 1);
    }

    #[test]
    fn clock_column_does_not_exclude_people_or_flight_contacts() {
        let mut rows = vec![line("Destination", 400, 70, 0.)];
        for (j, title) in ["Firenze", "Napoli", "Padova"].iter().enumerate() {
            let y = 116 + 48 * j as u32;
            rows.push(line("11:45", 60, y, 0.));
            rows.push(line(title, 400, y, 0.99));
            rows.push(line("Ravi", 710, y, 0.99));
        }
        let out = detect_page(&rows);
        assert!(!out
            .iter()
            .any(|m| m.kind == "name" && (390..410).contains(&m.x) && m.y > 95));
        assert_eq!(
            out.iter().filter(|m| m.kind == "name" && m.x > 680).count(),
            3
        );
        rows[0] = line("Participant", 400, 70, 0.);
        assert!(detect_page(&rows)
            .iter()
            .any(|m| m.x > 390 && m.x < 410 && m.y > 95));
    }

    #[test]
    fn swatches_require_matching_codes_and_preserve_labeled_contacts() {
        let mut rows = Vec::new();
        for (j, text) in ["Indigo", "Marigold", "Lavender", "Lilac"]
            .iter()
            .enumerate()
        {
            let x = 32 + 240 * j as u32;
            rows.push(line(text, x, 310, 0.99));
            rows.push(line("#A357BC", x, 348, 0.));
        }
        assert!(!detect_page(&rows).iter().any(|m| m.kind == "name"));
        rows.push(line("User", 32, 276, 0.));
        rows.push(line("lavender@example.org", 512, 330, 0.));
        let out = detect_page(&rows);
        assert!(out
            .iter()
            .any(|m| m.kind == "name" && m.x < 35 && m.bottom > 310));
        assert!(out
            .iter()
            .any(|m| m.kind == "name" && m.x > 500 && m.bottom > 310));
    }

    #[test]
    fn repeated_measurements_need_context_and_keep_contacts() {
        let mut rows = Vec::new();
        for (j, text) in ["Fern", "Poppy", "Clover", "Aster"].iter().enumerate() {
            let x = 32 + 220 * j as u32;
            rows.push(line(text, x, 305, 0.99));
            rows.push(line("120 ml", x, 343, 0.));
        }
        assert!(!detect_page(&rows).iter().any(|m| m.kind == "name"));
        rows.push(line("User", 32, 271, 0.));
        rows.push(line("clover@example.org", 472, 322, 0.));
        let contacts = detect_page(&rows);
        assert!(contacts
            .iter()
            .any(|m| m.kind == "name" && m.x < 35 && m.bottom > 305));
        assert!(contacts
            .iter()
            .any(|m| m.kind == "name" && m.x > 460 && m.bottom > 305));
        let isolated = &rows[..2];
        assert!(detect_page(isolated).iter().any(|m| m.kind == "name"));
    }

    #[test]
    fn map_list_needs_several_distances_and_respects_identity_fields() {
        let mut rows = vec![];
        for (j, place) in ["Sunset", "Harbour", "Highlands", "Lakeside"]
            .iter()
            .enumerate()
        {
            let y = 105 + 48 * j as u32;
            rows.push(line(place, 80, y, 0.98));
            rows.push(line("2.4 km", 520, y, 0.));
        }
        assert!(!detect_page(&rows).iter().any(|m| m.kind == "name"));
        rows.push(line("Participant", 80, 60, 0.));
        assert_eq!(
            detect_page(&rows)
                .iter()
                .filter(|m| m.kind == "name" && m.y > 85)
                .count(),
            4
        );
    }

    #[test]
    fn track_times_do_not_suppress_a_byline() {
        let mut rows = vec![
            line("Queue", 700, 60, 0.),
            line("Twilight echoes", 50, 230, 0.98),
            line("01:22", 50, 270, 0.),
            line("04:51", 250, 270, 0.),
        ];
        for y in [100, 150, 200, 250] {
            rows.push(line("03:55", 900, y, 0.));
        }
        assert!(!detect_page(&rows)
            .iter()
            .any(|m| m.kind == "name" && m.y > 210 && m.x < 100));
        rows[1] = line("Author: Mirjam", 50, 230, 0.98);
        assert!(detect_page(&rows)
            .iter()
            .any(|m| m.kind == "name" && m.y > 210 && m.right > 125));
    }
}
