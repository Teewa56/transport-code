// Rust code for a proposed decentralized transport system for FUTA
// to manage the flow of students early in the morning
//Buses depart at staggered intervals to avoid park congestion

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Park {
    students: i64,
    busses: i32,
    drivers: i32,
}

impl Park {
    pub fn new(students: i64, busses: i32, drivers: i32) -> Self {
        Park { students, busses, drivers }
    }
}

#[derive(Debug, Clone)]
pub struct Student {
    id: u32,
    location: i64, // distance from park in meters
    time_to_park: i64, // time in seconds to move from house to park
    destination: String, // e.g., "SEET", "SAAT", "SPS"
}

impl Student {
    pub fn new(id: u32, location: i64, time_to_park: i64, destination: String) -> Self {
        Student {
            id,
            location,
            time_to_park,
            destination,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BusStop {
    name: String,
    distance_from_park: i32, // in meters
    estimated_time: i32, // in seconds
    route: Vec<String>, // junctions encountered from park
}

impl BusStop {
    pub fn new(name: String, distance_from_park: i32, estimated_time: i32, route: Vec<String>) -> Self {
        BusStop {
            name,
            distance_from_park,
            estimated_time,
            route,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Bus {
    id: u32,
    location: i64, // current position (initially at park = 0)
    current_stop: Option<String>,
    capacity: i32,
    passengers: Vec<u32>, // student IDs
    driver_id: u32,
}

impl Bus {
    pub fn new(id: u32, capacity: i32, driver_id: u32) -> Self {
        Bus {
            id,
            location: 0,
            current_stop: None,
            capacity,
            passengers: Vec::new(),
            driver_id,
        }
    }

    pub fn add_passenger(&mut self, student_id: u32) -> Result<(), String> {
        if self.passengers.len() < self.capacity as usize {
            self.passengers.push(student_id);
            Ok(())
        } else {
            Err(format!("Bus {} is at full capacity", self.id))
        }
    }
}

pub trait Movement {
    fn move_to(&mut self, destination: i64, time: i64) -> Result<(), String>;
    fn get_location(&self) -> i64;
}

impl Movement for Student {
    fn move_to(&mut self, destination: i64, time: i64) -> Result<(), String> {
        self.location = destination;
        self.time_to_park = time;
        Ok(())
    }

    fn get_location(&self) -> i64 {
        self.location
    }
}

impl Movement for Bus {
    fn move_to(&mut self, destination: i64, time: i64) -> Result<(), String> {
        self.location = destination;
        Ok(())
    }

    fn get_location(&self) -> i64 {
        self.location
    }
}

pub struct TransportSystem {
    park: Park,
    students: HashMap<u32, Student>,
    busses: HashMap<u32, Bus>,
    bus_stops: HashMap<String, BusStop>,
}

impl TransportSystem {
    pub fn new() -> Self {
        let park = Park::new(1000, 30, 30);
        
        // Initialize bus stops
        let mut bus_stops = HashMap::new();
        bus_stops.insert(
            "SEET".to_string(),
            BusStop::new("SEET".to_string(), 500, 180, vec!["Physics Junction".to_string(), "Roundabout".to_string()])
        );
        bus_stops.insert(
            "SAAT".to_string(),
            BusStop::new("SAAT".to_string(), 600, 200, vec!["Physics Junction".to_string()])
        );
        bus_stops.insert(
            "SPS".to_string(),
            BusStop::new("SPS".to_string(), 400, 150, vec!["Main Gate".to_string()])
        );
        bus_stops.insert(
            "New Hostel".to_string(),
            BusStop::new("New Hostel".to_string(), 700, 240, vec!["Roundabout".to_string(), "School Gate".to_string()])
        );

        TransportSystem {
            park,
            students: HashMap::new(),
            busses: HashMap::new(),
            bus_stops,
        }
    }

    pub fn register_student(&mut self, student: Student) {
        self.students.insert(student.id, student);
    }

    pub fn register_bus(&mut self, bus: Bus) {
        self.busses.insert(bus.id, bus);
    }

    pub fn assign_students_to_busses(&mut self) -> Result<(), String> {
        // Group students by destination
        let mut students_by_dest: HashMap<String, Vec<u32>> = HashMap::new();
        
        for (id, student) in &self.students {
            students_by_dest
                .entry(student.destination.clone())
                .or_insert_with(Vec::new)
                .push(*id);
        }

        // Assign busses to destinations based on demand
        let mut bus_iter = self.busses.values_mut();
        
        for (dest, student_ids) in students_by_dest {
            let students_count = student_ids.len();
            let busses_needed = (students_count as f32 / 30.0).ceil() as usize; // assuming 30 capacity
            
            for _ in 0..busses_needed {
                if let Some(bus) = bus_iter.next() {
                    bus.current_stop = Some(dest.clone());
                    
                    // Assign students to this bus
                    for &student_id in student_ids.iter().take(bus.capacity as usize) {
                        let _ = bus.add_passenger(student_id);
                    }
                }
            }
        }

        Ok(())
    }

    pub fn optimize_schedule(&self) -> Vec<(u32, String, i32)> {
        // Returns: (bus_id, destination, departure_time_offset)
        // This spreads out departures to avoid congestion
        let mut schedule = Vec::new();
        let interval = 120; // 2 minutes between departures
        
        for (idx, (bus_id, bus)) in self.busses.iter().enumerate() {
            if let Some(dest) = &bus.current_stop {
                schedule.push((*bus_id, dest.clone(), (idx as i32) * interval));
            }
        }
        
        schedule
    }
}

pub fn main() {
    println!("FUTA Decentralized Transport System");
    
    let mut system = TransportSystem::new();
    
    // Register some busses
    for i in 1..=30 {
        system.register_bus(Bus::new(i, 30, i));
    }
    
    // Register some students
    for i in 1..=100 {
        let dest = match i % 4 {
            0 => "SEET",
            1 => "SAAT",
            2 => "SPS",
            _ => "New Hostel",
        };
        system.register_student(Student::new(i, 1000 + (i as i64 * 10), 300, dest.to_string()));
    }
    
    // Assign students to busses
    system.assign_students_to_busses().unwrap();
    
    // Get optimized schedule
    let schedule = system.optimize_schedule();
    
    println!("\nOptimized Bus Schedule:");
    for (bus_id, dest, offset) in schedule.iter().take(10) {
        println!("Bus {}: to {} departs at T+{}s", bus_id, dest, offset);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_student_movement() {
        let mut student = Student::new(1, 1000, 300, "SEET".to_string());
        
        assert_eq!(student.get_location(), 1000);
        
        student.move_to(500, 150).unwrap();
        assert_eq!(student.get_location(), 500);
        assert_eq!(student.time_to_park, 150);
    }

    #[test]
    fn test_bus_capacity() {
        let mut bus = Bus::new(1, 30, 1);
        
        for i in 1..=30 {
            assert!(bus.add_passenger(i).is_ok());
        }
        
        assert!(bus.add_passenger(31).is_err());
    }

    #[test]
    fn test_bus_movement() {
        let mut bus = Bus::new(1, 30, 1);
        
        assert_eq!(bus.get_location(), 0);
        
        bus.move_to(500, 180).unwrap();
        assert_eq!(bus.get_location(), 500);
    }

    #[test]
    fn test_system_initialization() {
        let system = TransportSystem::new();
        
        assert_eq!(system.park.students, 1000);
        assert_eq!(system.park.busses, 30);
        assert!(system.bus_stops.contains_key("SEET"));
        assert!(system.bus_stops.contains_key("SAAT"));
    }
}