use jiff::civil::DateTime;
use jiff::{Unit, Zoned};
use jiff::tz::TimeZone;
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct DatetimeLocalViewModel {
    value: Signal<Option<Zoned>>,
    on_change: Callback<Option<Zoned>>,
    time_zone: StoredValue<TimeZone>,
}

impl DatetimeLocalViewModel {
    #[must_use]
    pub fn new(value: Signal<Option<Zoned>>, on_change: Callback<Option<Zoned>>, time_zone: TimeZone) -> Self {
        Self {
            value,
            on_change,
            time_zone: StoredValue::new(time_zone),
        }
    }

    #[must_use]
    pub fn text(self) -> String {
        let time_zone = self.time_zone.get_value();
        self.value
            .with(|value| value.as_ref().and_then(|value| value.with_time_zone(time_zone).datetime().round(Unit::Minute).ok()))
            .map_or_default(|value| value.to_string())
    }

    pub fn change(self, text: &str) {
        let time_zone = self.time_zone.get_value();
        let next = text.parse::<DateTime>().ok().and_then(|value| value.to_zoned(time_zone).ok());
        if self.value.with_untracked(|value| *value != next) {
            self.on_change.run(next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::owner;
    use fake::{Fake, Faker};
    use jiff::tz::Offset;

    fn minute() -> DateTime {
        Faker
            .fake::<DateTime>()
            .with()
            .second(0)
            .subsec_nanosecond(0)
            .build()
            .expect("invalid datetime")
    }

    fn zone() -> TimeZone {
        TimeZone::fixed(Faker.fake::<Offset>())
    }

    fn utc(at: DateTime) -> Zoned {
        at.to_zoned(TimeZone::UTC).expect("invalid UTC datetime")
    }

    fn picker(value: Option<Zoned>, time_zone: TimeZone) -> (DatetimeLocalViewModel, RwSignal<Vec<Option<Zoned>>>) {
        let requested = RwSignal::new(Vec::new());
        let model = DatetimeLocalViewModel::new(
            Signal::stored(value),
            Callback::new(move |next| requested.update(|requested| requested.push(next))),
            time_zone,
        );
        (model, requested)
    }

    #[test]
    fn empty_value_is_empty_text() {
        let _owner = owner();
        let (model, _) = picker(None, zone());

        let shown = model.text();

        assert_eq!(shown, "");
    }

    #[test]
    fn value_is_minute_text() {
        let _owner = owner();
        let at = minute();
        let (model, _) = picker(Some(utc(at)), TimeZone::UTC);

        let shown = model.text();

        assert_eq!(shown, at.to_string());
    }

    #[test]
    fn text_is_in_time_zone() {
        let _owner = owner();
        let at = minute();
        let time_zone = zone();
        let expected = utc(at).with_time_zone(time_zone.clone()).datetime().to_string();
        let (model, _) = picker(Some(utc(at)), time_zone);

        let shown = model.text();

        assert_eq!(shown, expected);
    }

    #[test]
    fn change_requests_value_in_time_zone() {
        let _owner = owner();
        let local = minute();
        let time_zone = zone();
        let expected = local.to_zoned(time_zone.clone()).expect("invalid local datetime").timestamp();
        let (model, requested) = picker(None, time_zone);

        model.change(&local.to_string());

        let timestamps: Vec<_> = requested.get_untracked().iter().map(|value| value.as_ref().map(Zoned::timestamp)).collect();
        assert_eq!(timestamps, vec![Some(expected)]);
    }

    #[test]
    fn cleared_input_requests_none() {
        let _owner = owner();
        let (model, requested) = picker(Some(utc(minute())), zone());

        model.change("");

        assert_eq!(requested.get_untracked(), vec![None]);
    }

    #[test]
    fn same_value_requests_nothing() {
        let _owner = owner();
        let at = minute();
        let (model, requested) = picker(Some(utc(at)), TimeZone::UTC);

        model.change(&at.to_string());

        assert_eq!(requested.get_untracked(), Vec::<Option<Zoned>>::new());
    }
}
