use chrono::{NaiveDateTime};

pub fn get_time_range_display(start: NaiveDateTime, end: NaiveDateTime) -> String {
    if start.date() == end.date() {
        format!("<p>{}</p><p>{}~{}</p>", 
            start.format("%Y/%m/%d"), 
            start.format("%H:%M"), 
            end.format("%H:%M"))
    } else {
        format!("<p>{}~</p><p> {}</p>", 
            start.format("%m/%d %H:%M"), 
            end.format("%m/%d %H:%M"))
    }
}
