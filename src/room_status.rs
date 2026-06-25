use crate::supabase::{Room, Application};
use chrono::{NaiveDate, Utc, Datelike};

pub struct RoomOccupancyInfo {
    pub application_id: String,
    pub tenant_name: String,
    pub expires_in_months: i64,
    pub end_date: String,
}

pub fn is_room_occupied(room: &Room) -> bool {
    let apps = match &room.applications {
        Some(a) => a,
        None => return false,
    };

    let today = Utc::now().date_naive();

    apps.iter().any(|app| {
        if app.status.as_deref() != Some("approved") {
            return false;
        }

        let info = match &app.personal_info {
            Some(i) => i,
            None => return false,
        };

        // Get move in date
        let move_in_str = info.move_in_date.as_ref();
        let move_in_date = match move_in_str {
            Some(s) => match NaiveDate::parse_from_str(s, "%Y-%m-%d") {
                Ok(d) => d,
                Err(_) => return false,
            },
            None => return false,
        };

        // Length of stay (months)
        let stay_str = info.length_of_stay.as_ref();
        let stay_months: i64 = match stay_str {
            Some(s) => s.parse().unwrap_or(12),
            None => 12,
        };

        // Calculate end date
        let end_date = add_months(move_in_date, stay_months);

        end_date >= today
    })
}

pub fn get_effective_room_status(room: &Room) -> &str {
    if is_room_occupied(room) {
        return "occupied";
    }

    if room.status.as_deref() == Some("occupied") {
        return "available";
    }

    room.status.as_deref().unwrap_or("available")
}

pub fn get_room_occupancy_info(room: &Room) -> Option<RoomOccupancyInfo> {
    let apps = room.applications.as_ref()?;
    let today = Utc::now().date_naive();

    for app in apps {
        if app.status.as_deref() != Some("approved") {
            continue;
        }

        let info = match &app.personal_info {
            Some(i) => i,
            None => continue,
        };

        let move_in_str = info.move_in_date.as_ref();
        let move_in_date = match move_in_str {
            Some(s) => match NaiveDate::parse_from_str(s, "%Y-%m-%d") {
                Ok(d) => d,
                Err(_) => continue,
            },
            None => continue,
        };

        let stay_str = info.length_of_stay.as_ref();
        let stay_months: i64 = match stay_str {
            Some(s) => s.parse().unwrap_or(12),
            None => 12,
        };

        let end_date = add_months(move_in_date, stay_months);

        if end_date >= today {
            let first_name = info.first_name.clone().unwrap_or_default();
            let last_name = info.last_name.clone().unwrap_or_default();
            let tenant_name = format!("{} {}", first_name, last_name).trim().to_string();
            let tenant_name = if tenant_name.is_empty() { "Anonymous".to_string() } else { tenant_name };

            let diff = end_date.signed_duration_since(today);
            let diff_days = diff.num_days();
            let diff_months = (diff_days as f64 / 30.0).ceil() as i64;

            return Some(RoomOccupancyInfo {
                application_id: app.id.clone(),
                tenant_name,
                expires_in_months: diff_months,
                end_date: end_date.format("%d/%m/%Y").to_string(),
            });
        }
    }

    None
}

// Helper to add months to a NaiveDate
fn add_months(date: NaiveDate, months: i64) -> NaiveDate {
    let mut year = date.year();
    let mut month = date.month() as i64 + months;
    
    if month > 12 {
        let years_to_add = (month - 1) / 12;
        year += years_to_add as i32;
        month = (month - 1) % 12 + 1;
    } else if month < 1 {
        let years_to_subtract = (12 - month) / 12;
        year -= years_to_subtract as i32;
        month = 12 - ((-month) % 12);
    }
    
    // Handle days overflow (e.g. Feb 31st)
    let mut day = date.day();
    loop {
        if let Some(d) = NaiveDate::from_ymd_opt(year, month as u32, day) {
            return d;
        }
        day -= 1;
        if day == 0 {
            break;
        }
    }
    
    date
}
