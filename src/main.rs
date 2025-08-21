use std::io::{self, Write};
use chrono::{DateTime, ParseError, Utc};

struct Event {
    name: String,
    date: DateTime<Utc>,
}

struct EventList<> {
    list: Vec<Event>
}

impl EventList {
    fn retrieve_events(&self) {

        if self.list.is_empty() {
            println!("No events in calendar")
        } else {
            for (index, value) in self.list.iter().enumerate() {
                println!("[{}] Name: {}, Date: {}", index, value.name, value.date.format("%Y-%m-%d %H:%M:%S"))
            }
        }
        
    }

    fn add_event(&mut self, event_name: String, date: String) -> Result<bool, ParseError> {

        self.list.push(Event { name: event_name, date: date.parse::<DateTime<Utc>>()? });

        Ok(true)

    }

    fn remove_event(&mut self, index: usize) {
        if index < self.list.len() {
            self.list.remove(index);
            println!("Event removed")
        } else {
            println!("Unable to remove event: invalid index")
        }
    }

}

fn main() {

    let mut calendar = EventList { list: Vec::new() };

    loop {

        print!("{esc}c", esc = 27 as char);
        println!("Welcome to the Event Manager");
        println!("Select action:");
        println!("[0] View Events");
        println!("[1] Add Events");
        println!("[2] Remove Events");
        println!("[3] Exit");

        let input = read_input("Input: ");

        let input = if input.is_empty() {
            None
        } else {
            match input.parse::<i32>() {
                Ok(num) => Some(num),
                Err(_) => None
            }
        };

        match input {
            Some(0) => menu_view_events(&calendar),
            Some(1) => {
                menu_add_event(&mut calendar)
            },
            Some(2) => remove_event(&mut calendar),
            Some(3) => break,
            _ => {
                println!("Invalid input");
                read_input("Press any key to continue: ");
            }
        }

    }

}

fn menu_add_event(calendar: &mut EventList) {

    print!("{esc}c", esc = 27 as char);
    let event_name = read_input("Enter Event name: ");
    let date = read_input("Enter date (YYYY-MM-DD): ");
    let time = read_input("Enter time (HH:MM:SS): ");

    let datetime = format!("{}T{}Z", date, time);

    let add = calendar.add_event(event_name, datetime);

    match add {
        Ok(e) => {
            if e {
                println!("Added event to schedule")
            } else {
                println!("Unable to event to schedule")
            }
        },
        Err(e) => println!("Unable to event to schedule: {}", e)
    }

    read_input("Press any key to continue: ");

}

fn menu_view_events(calendar: &EventList) {
    print!("{esc}c", esc = 27 as char);
    calendar.retrieve_events();
    read_input("Press any key to continue: ");
}

fn remove_event(calendar: &mut EventList) {
    print!("{esc}c", esc = 27 as char);
    calendar.retrieve_events();
    let index = read_input("Please enter the index of the event to remove: ").parse().unwrap();
    calendar.remove_event(index);
    read_input("Press any key to continue: ");
}

fn read_input(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().unwrap();

    let mut _input = String::new();
    io::stdin().read_line(&mut _input).expect("Invalid input");
    _input.trim().to_string()
}