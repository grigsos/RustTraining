use std::sync::mpsc;
use std::thread;

use concurrency::ex04::*;

#[test]
fn squares_arrive_in_order() {
    let (tx, rx) = mpsc::channel();
    send_squares(vec![1, 2, 3], tx);
    let got: Vec<u32> = rx.iter().collect();
    assert_eq!(got, vec![1, 4, 9], "one sender keeps its own order");
}

#[test]
fn collects_from_another_thread() {
    let (tx, rx) = mpsc::channel();
    let producer = thread::spawn(move || {
        for n in [5, 6, 7] {
            tx.send(n).unwrap();
        }
    });
    assert_eq!(
        collect_all(rx),
        vec![5, 6, 7],
        "receive until the channel closes"
    );
    producer.join().unwrap();
}

#[test]
fn every_worker_reports() {
    assert_eq!(
        worker_reports(3),
        vec!["worker 1 done", "worker 2 done", "worker 3 done"],
        "one message per worker, sorted"
    );
}

#[test]
fn no_workers_no_reports() {
    assert!(
        worker_reports(0).is_empty(),
        "with no workers, nothing arrives"
    );
}
