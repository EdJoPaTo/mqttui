use time::PlainDateTime;

#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(untagged)]
pub enum Time {
    Retained,
    Local(PlainDateTime),
}

impl Time {
    pub fn new_now(retain: bool) -> Self {
        if retain {
            Self::Retained
        } else {
            let now = time::OffsetDateTime::now_local().expect("Should get current local time");
            Self::Local(PlainDateTime::new(now.date(), now.time()))
        }
    }

    pub const fn as_optional(&self) -> Option<&PlainDateTime> {
        if let Self::Local(time) = self {
            Some(time)
        } else {
            None
        }
    }

    #[cfg(test)]
    pub const fn datetime_example() -> PlainDateTime {
        time::macros::datetime!(1996-12-19 16:39:57)
    }
}

impl std::fmt::Display for Time {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Retained => fmt.pad("RETAINED"),
            Self::Local(time) => {
                let hour = time.hour();
                let minute = time.minute();
                let second = time.second();
                let millis = time.millisecond();
                fmt.write_fmt(format_args!(
                    "{hour:>2}:{minute:>02}:{second:>02}.{millis:>03}"
                ))
            }
        }
    }
}

#[test]
fn new_now_retained() {
    let result = Time::new_now(true);
    dbg!(result);
    assert!(matches!(result, Time::Retained));
}

#[test]
fn optional_retained() {
    let time = Time::Retained;
    assert_eq!(time.as_optional(), None);
}

#[test]
fn optional_time() {
    let date = Time::datetime_example();
    let time = Time::Local(date);
    assert_eq!(time.as_optional(), Some(&date));
}

#[test]
fn local_to_string() {
    let date = Time::datetime_example();
    let time = Time::Local(date);
    assert_eq!(time.to_string(), "16:39:57.000");
}

#[test]
fn retained_to_string() {
    let time = Time::Retained;
    assert_eq!(time.to_string(), "RETAINED");
}

#[test]
fn retained_fmt_width() {
    let time = Time::Retained;
    let time = format!("{time:12}");
    assert_eq!(time, "RETAINED    ");
}
