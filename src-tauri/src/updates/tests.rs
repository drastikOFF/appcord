use super::schedule::Schedule;
use chrono::{NaiveDate, NaiveDateTime};

fn at(day: u32, hour: u32, minute: u32) -> NaiveDateTime
{
    let date = NaiveDate::from_ymd_opt(2026, 12, day).unwrap();

    date.and_hms_opt(hour, minute, 0).unwrap()
}

fn check_at(now: NaiveDateTime, has_worked: bool) -> Schedule
{
    let mut schedule = Schedule::new(now);

    assert!(schedule.is_due(now));
    schedule.plan_next(now, has_worked);
    schedule
}

#[test]
fn checks_at_startup_then_the_same_evening()
{
    let schedule = check_at(at(30, 9, 0), true);

    assert!(!schedule.is_due(at(30, 19, 41)));
    assert!(schedule.is_due(at(30, 19, 42)));
}

#[test]
fn checks_once_a_day()
{
    let mut schedule = check_at(at(30, 9, 0), true);

    schedule.plan_next(at(30, 19, 42), true);
    assert!(!schedule.is_due(at(30, 23, 59)));
    assert!(!schedule.is_due(at(31, 19, 41)));
    assert!(schedule.is_due(at(31, 19, 42)));
}

#[test]
fn waits_for_the_next_evening_when_started_late()
{
    let schedule = check_at(at(30, 22, 0), true);

    assert!(!schedule.is_due(at(31, 19, 41)));
    assert!(schedule.is_due(at(31, 19, 42)));
}

#[test]
fn catches_up_after_a_night_asleep()
{
    let schedule = check_at(at(29, 9, 0), true);

    assert!(schedule.is_due(at(30, 8, 0)));
}

#[test]
fn tries_again_soon_after_a_failure()
{
    let schedule = check_at(at(30, 9, 0), false);
    let evening = check_at(at(30, 19, 35), false);

    assert!(!schedule.is_due(at(30, 9, 9)));
    assert!(schedule.is_due(at(30, 9, 10)));
    assert!(evening.is_due(at(30, 19, 42)));
}
