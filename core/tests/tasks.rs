use chrono::NaiveDate;
use organa_core::{Database, Error, NewTask, Priority, Source, Space, Task, TaskFilter};
use uuid::Uuid;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn ids(tasks: &[Task]) -> Vec<Uuid> {
    tasks.iter().map(|t| t.id).collect()
}

#[test]
fn create_and_read_back() {
    let db = Database::open_in_memory().unwrap();

    let created = db
        .create_task(
            NewTask::new("Study maths", Space::School)
                .description("Chapters 3 and 4")
                .priority(Priority::High)
                .due(date(2027, 1, 10)),
        )
        .unwrap();

    let read = db.get_task(created.id).unwrap().expect("task should exist");
    assert_eq!(read, created);
    assert!(!read.done);
    assert_eq!(read.source, Source::Local);
}

#[test]
fn missing_task_is_none() {
    let db = Database::open_in_memory().unwrap();
    assert_eq!(db.get_task(Uuid::now_v7()).unwrap(), None);
}

#[test]
fn filter_by_space_and_hide_done() {
    let db = Database::open_in_memory().unwrap();
    let report = db.create_task(NewTask::new("Report", Space::Work)).unwrap();
    db.create_task(NewTask::new("Groceries", Space::Personal))
        .unwrap();
    let email = db
        .create_task(NewTask::new("Email client", Space::Work))
        .unwrap();
    db.toggle_task(email.id).unwrap();

    assert_eq!(db.list_tasks(&TaskFilter::default()).unwrap().len(), 2);

    let work_open = TaskFilter {
        space: Some(Space::Work),
        ..Default::default()
    };
    assert_eq!(ids(&db.list_tasks(&work_open).unwrap()), vec![report.id]);

    let work_all = TaskFilter {
        space: Some(Space::Work),
        include_done: true,
    };
    assert_eq!(
        ids(&db.list_tasks(&work_all).unwrap()),
        vec![report.id, email.id]
    );
}

#[test]
fn sorted_by_due_date_then_priority() {
    let db = Database::open_in_memory().unwrap();
    let undated = db
        .create_task(NewTask::new("Someday", Space::Personal))
        .unwrap();
    let later = db
        .create_task(NewTask::new("February", Space::Personal).due(date(2027, 2, 1)))
        .unwrap();
    let soon_normal = db
        .create_task(NewTask::new("January normal", Space::Personal).due(date(2027, 1, 5)))
        .unwrap();
    let soon_high = db
        .create_task(
            NewTask::new("January high", Space::Personal)
                .due(date(2027, 1, 5))
                .priority(Priority::High),
        )
        .unwrap();

    assert_eq!(
        ids(&db.list_tasks(&TaskFilter::default()).unwrap()),
        vec![soon_high.id, soon_normal.id, later.id, undated.id]
    );
}

#[test]
fn update_bumps_updated_at() {
    let db = Database::open_in_memory().unwrap();
    let mut task = db
        .create_task(NewTask::new("Draft", Space::Personal))
        .unwrap();
    let before = task.updated_at;

    task.title = "Final title".to_string();
    task.space = Space::Work;
    std::thread::sleep(std::time::Duration::from_millis(2));
    db.update_task(&mut task).unwrap();

    assert!(task.updated_at > before);
    assert_eq!(db.get_task(task.id).unwrap().unwrap(), task);
}

#[test]
fn delete_hides_task() {
    let db = Database::open_in_memory().unwrap();
    let task = db
        .create_task(NewTask::new("Throw away", Space::Personal))
        .unwrap();

    db.delete_task(task.id).unwrap();

    assert_eq!(db.get_task(task.id).unwrap(), None);
    assert!(db.list_tasks(&TaskFilter::default()).unwrap().is_empty());
    assert!(matches!(db.delete_task(task.id), Err(Error::NotFound(_))));
}

#[test]
fn external_items_are_not_duplicated() {
    let db = Database::open_in_memory().unwrap();
    let new = NewTask::new("Imported", Space::School).source(Source::External {
        provider: "ics".to_string(),
        external_id: "event-42@example.com".to_string(),
    });

    db.create_task(new.clone()).unwrap();
    assert!(matches!(db.create_task(new), Err(Error::Database(_))));
}

#[test]
fn data_persists_across_reopen() {
    let path = std::env::temp_dir().join(format!("organa-test-{}.db", Uuid::now_v7()));

    let id = {
        let db = Database::open(&path).unwrap();
        db.create_task(NewTask::new("Persistent", Space::Personal))
            .unwrap()
            .id
    };

    let db = Database::open(&path).unwrap();
    assert_eq!(db.get_task(id).unwrap().unwrap().title, "Persistent");

    drop(db);
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}
