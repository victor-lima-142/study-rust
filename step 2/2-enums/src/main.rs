fn main() {
    let sunday: DayOfWeek = DayOfWeek::Sunday;
    let monday: DayOfWeek = DayOfWeek::Monday;
    let tuesday: DayOfWeek = DayOfWeek::Tuesday;
    let wednesday: DayOfWeek = DayOfWeek::Wednesday;
    let thursday: DayOfWeek = DayOfWeek::Thursday;
    let friday: DayOfWeek = DayOfWeek::Friday;
    let saturday: DayOfWeek = DayOfWeek::Saturday;

    let list_of_days: [DayOfWeek; 7] = [
        sunday, monday, tuesday, wednesday, thursday, friday, saturday
    ];

    for day in list_of_days {
        let is_weekend: bool = is_weekend(&day);
        let day_str = day.as_str();
        if is_weekend {
            println!("{} is a weekend", &day_str);
        } else {
            println!("{} is not a weekend", &day_str);
        }
    }
}

enum DayOfWeek {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl DayOfWeek {
    fn as_str(&self) -> &str {
        match self {
            DayOfWeek::Sunday => "Sunday",
            DayOfWeek::Monday => "Monday",
            DayOfWeek::Tuesday => "Tuesday",
            DayOfWeek::Wednesday => "Wednesday",
            DayOfWeek::Thursday => "Thursday",
            DayOfWeek::Friday => "Friday",
            DayOfWeek::Saturday => "Saturday",
        }
    }
}


fn is_weekend(day: &DayOfWeek) -> bool {
    match day {
        DayOfWeek::Friday => true,
        DayOfWeek::Saturday => true,
        DayOfWeek::Sunday => true,
        _ => false
    }
}

