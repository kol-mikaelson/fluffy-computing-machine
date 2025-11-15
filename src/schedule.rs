use chrono::{DateTime, Local, NaiveTime, Timelike, Weekday, Duration, Datelike};
use crate::config::Config;
use anyhow::{Result, anyhow};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ScheduledClass {
    pub course_code: String,
    pub course_name: String,
    pub day: Weekday,
    pub start_time: NaiveTime,
    pub duration_minutes: u64,
    pub joined: bool,
}

impl ScheduledClass {
    pub fn start_datetime(&self, base_date: DateTime<Local>) -> DateTime<Local> {
        let days_until = (self.day.num_days_from_monday() as i32 - base_date.weekday().num_days_from_monday() as i32 + 7) % 7;
        let target_date = if days_until == 0 && base_date.time() > self.start_time {
            base_date + Duration::days(7) // Next week
        } else {
            base_date + Duration::days(days_until as i64)
        };
        
        target_date.date_naive().and_time(self.start_time).and_local_timezone(Local).unwrap()
    }

    pub fn should_join_class(&self, config: &Config, current_time: DateTime<Local>) -> bool {
        if self.joined {
            return false;
        }

        let class_start = self.start_datetime(current_time);
        let join_time = class_start - Duration::minutes(config.schedule.join_before_minutes as i64);
        
        current_time >= join_time && current_time < class_start + Duration::minutes(self.duration_minutes as i64)
    }

    pub fn should_stay_for_next_class(&self, next_class: &ScheduledClass, config: &Config) -> bool {
        if !config.schedule.stay_in_consecutive_classes {
            return false;
        }

        // Check if next class is the same course or related (e.g., CS101 and CS101-LAB)
        let is_same_course = self.course_code == next_class.course_code ||
            self.course_code.split('-').next() == next_class.course_code.split('-').next();

        if !is_same_course {
            return false;
        }

        // Check if classes are consecutive (within buffer time)
        let current_end = self.start_datetime(Local::now()) + Duration::minutes(self.duration_minutes as i64);
        let next_start = next_class.start_datetime(Local::now());
        let gap = next_start - current_end;

        gap <= Duration::minutes(config.schedule.consecutive_class_buffer_minutes as i64) && gap >= Duration::zero()
    }

    pub fn is_in_progress(&self, current_time: DateTime<Local>) -> bool {
        let class_start = self.start_datetime(current_time);
        let class_end = class_start + Duration::minutes(self.duration_minutes as i64);
        
        current_time >= class_start && current_time < class_end
    }
}

#[derive(Debug)]
pub struct ScheduleManager {
    config: Config,
    classes: Vec<ScheduledClass>,
    joined_today: HashMap<String, bool>,
}

impl ScheduleManager {
    pub fn new(config: Config) -> Result<Self> {
        let mut manager = Self {
            classes: Vec::new(),
            joined_today: HashMap::new(),
            config,
        };
        
        manager.load_schedule()?;
        Ok(manager)
    }

    fn load_schedule(&mut self) -> Result<()> {
        self.classes.clear();
        
        for course in &self.config.courses {
            for schedule in &course.schedule {
                let day = self.parse_day(&schedule.day)?;
                let start_time = NaiveTime::parse_from_str(&schedule.time, "%H:%M")
                    .map_err(|e| anyhow!("Invalid time format for {}: {}", schedule.time, e))?;
                
                let scheduled_class = ScheduledClass {
                    course_code: course.code.clone(),
                    course_name: course.name.clone(),
                    day,
                    start_time,
                    duration_minutes: schedule.duration_minutes,
                    joined: false,
                };
                
                self.classes.push(scheduled_class);
            }
        }
        
        Ok(())
    }

    fn parse_day(&self, day_str: &str) -> Result<Weekday> {
        match day_str.to_lowercase().as_str() {
            "monday" => Ok(Weekday::Mon),
            "tuesday" => Ok(Weekday::Tue),
            "wednesday" => Ok(Weekday::Wed),
            "thursday" => Ok(Weekday::Thu),
            "friday" => Ok(Weekday::Fri),
            "saturday" => Ok(Weekday::Sat),
            "sunday" => Ok(Weekday::Sun),
            _ => Err(anyhow!("Invalid day: {}", day_str)),
        }
    }

    pub fn get_next_class(&self) -> Option<&ScheduledClass> {
        let now = Local::now();
        let mut next_class: Option<&ScheduledClass> = None;
        let mut min_duration = Duration::MAX;

        for class in &self.classes {
            if class.joined {
                continue;
            }

            let class_start = class.start_datetime(now);
            let time_until = class_start - now;
            
            if time_until > Duration::zero() && time_until < min_duration {
                min_duration = time_until;
                next_class = Some(class);
            }
        }

        next_class
    }

    pub fn get_next_class_after(&self, current_class: &ScheduledClass) -> Option<&ScheduledClass> {
        let now = Local::now();
        let current_end = current_class.start_datetime(now) + Duration::minutes(current_class.duration_minutes as i64);
        
        self.classes
            .iter()
            .filter(|class| {
                // Don't return the same class
                class.course_code != current_class.course_code || 
                class.day != current_class.day ||
                class.start_time != current_class.start_time
            })
            .filter(|class| {
                // Only consider classes that start after current class ends
                let class_start = class.start_datetime(now);
                class_start > current_end
            })
            .min_by_key(|class| {
                let class_start = class.start_datetime(now);
                class_start - current_end
            })
    }

    pub fn should_stay_in_current_class(&self, current_class: &ScheduledClass) -> bool {
        if let Some(next_class) = self.get_next_class_after(current_class) {
            current_class.should_stay_for_next_class(next_class, &self.config)
        } else {
            false
        }
    }

    pub fn get_classes_to_join(&self) -> Vec<&ScheduledClass> {
        let now = Local::now();
        self.classes
            .iter()
            .filter(|class| class.should_join_class(&self.config, now))
            .collect()
    }

    pub fn get_current_classes(&self) -> Vec<&ScheduledClass> {
        let now = Local::now();
        self.classes
            .iter()
            .filter(|class| class.is_in_progress(now))
            .collect()
    }

    pub fn get_upcoming_classes_today(&self) -> Vec<&ScheduledClass> {
        let now = Local::now();
        let today = now.weekday();
        
        self.classes
            .iter()
            .filter(|class| {
                class.day == today && 
                !class.joined &&
                class.start_datetime(now).time() > now.time()
            })
            .collect()
    }

    pub fn mark_class_joined(&mut self, course_code: &str) -> Result<()> {
        let today = Local::now().weekday();
        
        for class in &mut self.classes {
            if class.course_code == course_code && class.day == today {
                class.joined = true;
                self.joined_today.insert(course_code.to_string(), true);
                return Ok(());
            }
        }
        
        Err(anyhow!("No scheduled class found for {} today", course_code))
    }

    pub fn mark_class_left(&mut self, course_code: &str) -> Result<()> {
        // This could be used to track when a class ends
        self.joined_today.insert(course_code.to_string(), false);
        Ok(())
    }

    pub fn reset_daily_status(&mut self) {
        let current_day = Local::now().weekday();
        
        for class in &mut self.classes {
            if class.day != current_day {
                class.joined = false;
            }
        }
        
        // Clear today's joined tracking at midnight
        let now = Local::now();
        if now.hour() == 0 && now.minute() == 0 {
            self.joined_today.clear();
        }
    }

    pub fn get_status_summary(&self) -> ScheduleStatus {
        let now = Local::now();
        let next_class = self.get_next_class();
        let current_classes = self.get_current_classes();
        let upcoming_today = self.get_upcoming_classes_today();
        
        // Check if we should stay in current class for next class
        let stay_for_next = if let Some(current_class) = current_classes.first() {
            self.should_stay_in_current_class(current_class)
        } else {
            false
        };
        
        ScheduleStatus {
            current_time: now,
            next_class: next_class.map(|c| c.course_code.clone()),
            current_classes: current_classes.iter().map(|c| c.course_code.clone()).collect(),
            upcoming_today: upcoming_today.iter().map(|c| c.course_code.clone()).collect(),
            total_classes_today: self.classes.iter().filter(|c| c.day == now.weekday()).count(),
            joined_classes_today: self.classes.iter().filter(|c| c.day == now.weekday() && c.joined).count(),
            stay_for_next_class: stay_for_next,
        }
    }

    pub fn get_time_until_next_class(&self) -> Option<Duration> {
        if let Some(next_class) = self.get_next_class() {
            let now = Local::now();
            let class_start = next_class.start_datetime(now);
            Some(class_start - now)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScheduleStatus {
    pub current_time: DateTime<Local>,
    pub next_class: Option<String>,
    pub current_classes: Vec<String>,
    pub upcoming_today: Vec<String>,
    pub total_classes_today: usize,
    pub joined_classes_today: usize,
    pub stay_for_next_class: bool,
}

impl ScheduleStatus {
    pub fn is_free(&self) -> bool {
        self.current_classes.is_empty()
    }

    pub fn has_classes_today(&self) -> bool {
        self.total_classes_today > 0
    }

    pub fn all_classes_joined_today(&self) -> bool {
        self.total_classes_today > 0 && self.joined_classes_today == self.total_classes_today
    }
}
