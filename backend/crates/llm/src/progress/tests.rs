use super::*;

#[tokio::test]
async fn test_progress_counts_items_across_pieces_and_estimates() {
    let p = Progress::new();
    scope(p.clone(), async {
        set_total(13);
        set_request(5, 2);
        request_start();
        let s = current_snapshot().unwrap();
        assert_eq!((s.phase, s.item_current, s.eta_secs), ("reading", 0, None));
        // Lesson objects are counted by depth; braces inside strings and nested objects are not.
        on_text(
            "{\"lessons\":[{\"activities\":\"a {b}\",\"requirements\":[{\"c",
            1,
        );
        on_text("ode\":null}],\"topic\":\"A \\\" {\"},{\"topic\":\"B\"", 1);
        let s = current_snapshot().unwrap();
        assert_eq!((s.phase, s.item_current, s.tokens), ("writing", 2, 2));
        request_end();
        set_done(5);
        let s = current_snapshot().unwrap();
        assert_eq!((s.phase, s.tokens), ("reading", 2));
    })
    .await;
    // Outside a scope nothing happens.
    on_text("x", 1);
    assert!(current_snapshot().is_none());
}

#[test]
fn test_eta_from_speed_and_tokens_per_item() {
    let p = Progress::new();
    p.with(|s| {
        s.items_total = 10;
        s.items_done = 4;
        s.items_request = 4;
        s.tokens_done = 1200;
        s.writing_secs_done = 400.0; // 3 tokens per second, 300 tokens per lesson
        s.reading_secs = Some(80.0); // 20 s per lesson of reading
    });
    let s = snapshot(&p);
    assert_eq!(s.tokens_per_sec, Some(3.0));
    assert_eq!(s.secs_per_item, Some(120.0));
    assert_eq!(s.eta_secs, Some(720)); // 6 lessons left
}

#[tokio::test]
async fn test_a_new_task_starts_from_the_figures_of_the_last_one() {
    let p = Progress::new();
    scope(p.clone(), async {
        seed(Prior {
            tokens_per_item: Some(300.0),
            rate: Some(3.0),
            reading_secs: Some(60.0),
            map_secs_per_item: None,
        });
        set_total(9);
        set_request(5, 2);
        request_start();
        let s = current_snapshot().unwrap();
        // 9 lessons x (100 s writing + 12 s reading each) before the first word.
        assert_eq!(
            (s.phase, s.secs_per_item, s.eta_secs),
            ("reading", Some(112.0), Some(1008))
        );
    })
    .await;
    assert_eq!(measured(&p).rate, None, "no own figures yet");
}

#[test]
fn test_a_new_part_keeps_the_estimate_of_the_finished_ones() {
    let p = Progress::new();
    p.with(|s| {
        s.items_total = 13;
        s.items_done = 5;
        s.items_request = 4;
        s.tokens_done = 2000;
        s.writing_secs_done = 500.0;
        s.reading_secs = Some(60.0);
        // The next part has begun writing its first lesson.
        s.first_token = Some(std::time::Instant::now());
        s.tokens = 50;
        s.items_seen = 1;
    });
    let s = snapshot(&p);
    assert_eq!(s.phase, "writing");
    assert!(s.eta_secs.is_some(), "{s:?}");
}

#[tokio::test]
async fn test_the_requirements_map_counts_steps_and_keeps_the_lesson_figures() {
    let p = Progress::new();
    scope(p.clone(), async {
        set_total(4);
        // Four lessons written: 1200 tokens.
        set_request(4, 2);
        request_start();
        on_text("{\"lessons\":[", 1200);
        request_end();
        set_done(4);
        // The map: a short request of a counted step (step 3 of 10, 100 tokens expected).
        set_label(Some("requirements_unit"), Some(100));
        set_step(3, 10);
        request_start();
        on_text("{\"ocena\":", 20);
        request_end();
        let s = current_snapshot().unwrap();
        assert_eq!(
            (s.label, s.step_current, s.step_total),
            (Some("requirements_unit"), 3, 10)
        );
    })
    .await;
    // The lesson figures are not diluted by the map's tokens or its short reading.
    let prior = measured(&p);
    assert_eq!(prior.tokens_per_item, Some(300.0));
    p.with(|s| {
        assert!(s.step_reading.is_some() && s.reading_secs.is_some());
        s.writing_secs_done = 100.0; // 12.2 tokens per second
        s.step_reading = Some(5.0);
    });
    // 100 - 0 tokens left at 12.2/s, plus 7 requests still to read at 5 s each.
    let eta = snapshot(&p).eta_secs.unwrap();
    assert_eq!(eta, (100.0 / 12.2_f64 + 35.0).round() as u64);
}

#[test]
fn test_the_map_time_per_lesson_counts_in_the_unit_and_the_queue() {
    let p = Progress::new();
    p.with(|s| {
        s.items_total = 10;
        s.items_done = 4;
        s.items_request = 4;
        s.tokens_done = 1200;
        s.writing_secs_done = 400.0; // 3 tokens per second, 300 tokens per lesson
        s.reading_secs = Some(80.0); // 20 s per lesson of reading
        s.prior.map_secs_per_item = Some(60.0);
    });
    let s = snapshot(&p);
    // 120 s per lesson to write and read, 60 s per lesson to match.
    assert_eq!(s.secs_per_item, Some(180.0));
    // 6 lessons left to write, then the map of all 10.
    assert_eq!(s.eta_secs, Some(720 + 600));
    // Once this task's map has run it is no longer ahead; its own figure is carried on.
    p.with(|s| {
        s.step_secs_done = 450.0;
        s.step_items = 10;
    });
    assert_eq!(snapshot(&p).eta_secs, Some(720));
    assert_eq!(measured(&p).map_secs_per_item, Some(45.0));
}
