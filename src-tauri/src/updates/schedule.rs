use chrono::{NaiveDateTime, NaiveTime, TimeDelta};

const DAILY_TIME: NaiveTime = NaiveTime::from_hms_opt(19, 42, 0).unwrap();
const RETRY: TimeDelta = TimeDelta::minutes(10);

/// When to look for updates: at first, then once a day at a fixed time.
/// Times are local.
pub struct Schedule {
    next: NaiveDateTime,
}

fn find_next_day(now: NaiveDateTime) -> NaiveDateTime
{
    let today = now.date().and_time(DAILY_TIME);

    if now < today {
        today
    } else {
        today + TimeDelta::days(1)
    }
}

impl Schedule {
    pub fn new(now: NaiveDateTime) -> Self
    {
        Self { next: now }
    }

    /// Stays true when the computer was asleep at the right time.
    pub fn is_due(&self, now: NaiveDateTime) -> bool
    {
        now >= self.next
    }

    /// A failure is often a lack of internet, so it is tried again soon.
    pub fn plan_next(&mut self, now: NaiveDateTime, has_worked: bool)
    {
        self.next = find_next_day(now);
        if !has_worked {
            self.next = self.next.min(now + RETRY);
        }
    }
}
