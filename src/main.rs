use std::{cell::RefCell, collections::HashMap, rc::Rc, vec};

struct Crabby {
    name: String,
    health: u8,
}

impl Crabby {
    fn healing(&mut self, amount: u8) {
        if self.health + amount > 100 {
            self.health = 100;
            return;
        }

        self.health += amount;
    }

    fn take_damage(&mut self, amount: u8) {
        self.health = self.health.saturating_sub(amount);
    }
}

enum CBStatus {
    Fighting,
    Collecting(u32),
    Defending,
}

struct Inventory<T> {
    items: T,
}

trait DisplayItem {
    fn display(&self);
}

impl<T> DisplayItem for Inventory<T>
where
    T: std::fmt::Debug,
{
    fn display(&self) {
        println!("{:?}", self.items);
    }
}

impl CBStatus {
    fn state_representation(&self) {
        match self {
            CBStatus::Fighting => println!("Fighting"),
            CBStatus::Collecting(amount) => println!("Collecting ({})", amount),
            CBStatus::Defending => println!("Defending"),
        }
    }

    fn state_representation_return(&self) -> String {
        match self {
            CBStatus::Fighting => "Fighting".to_string(),
            CBStatus::Collecting(amount) => format!("Collecting ({})", amount),
            CBStatus::Defending => "Defending".to_string(),
        }
    }
}

fn open_chest(is_empty: bool) -> Option<String> {
    if is_empty {
        None
    } else {
        Some(String::from("Treasure"))
    }
}

fn open_door(is_danger: bool) -> Result<String, String> {
    if is_danger {
        Err("Dangerous".to_string())
    } else {
        Ok(String::from("Door is open"))
    }
}

fn main() {
    let temp = 5;
    println!("The value of temp is {}", temp);
    println!("Hello, Disorn Thampithakpong 😍");
    let a = 10;
    let b = 10.3;
    let c: i32 = a + b as i32;
    println!("The value of a is {}", a);
    println!("The value of b is {}", b);
    println!("The value of c is {}", c);
    let str: String = String::from("Hello, World!");
    println!("The value of str is {}", str);
    let mut str = String::from("Hello, World!");
    str.push_str("!");
    println!("The value of str is {}", str);
    let result = test_fn();
    println!("The result of test_fn is {}", result);

    // Ownership and borrowing
    let mut treasure = String::from("Gold");
    let friend1 = &treasure;
    let friend2 = &treasure;
    println!("Friend 1: {}", friend1);
    println!("Friend 2: {}", friend2);

    let trust_friend = &mut treasure;
    trust_friend.push_str(" and Silver");
    println!("Trust Friend: {}", trust_friend);
    println!("Treasure: {}", treasure);

    // Lifetime
    let map1 = "Ancient Map";
    let map2 = "Modern Map";
    let longest = longest_map(map1, map2);
    println!("Longest Map: {}", longest);

    // Struct
    let mut crabby = Crabby {
        name: String::from("Crabby"),
        health: 100,
    };
    println!("Crabby's name: {}", crabby.name);
    crabby.take_damage(20);
    println!("Crabby's health: {}", crabby.health);
    crabby.healing(50);
    println!("Crabby's health: {}", crabby.health);

    // Enum
    let status = CBStatus::Collecting(15);
    status.state_representation();
    println!("{}", status.state_representation_return());

    // Traits and Generics
    let inventory = Inventory { items: "dfdfd" };
    inventory.display();

    // String and &str
    let map = String::from("Ancient Map");
    let borrow_map = &map;
    println!("Borrowed Map: {}", borrow_map);
    let mut crabby_map = borrow_map.to_string();
    crabby_map.push_str(" and Silver");
    println!("Crabby's Map: {}", crabby_map);

    // Vector
    let mut treasures = vec!["Gold"];
    treasures.push("Silver");
    println!("Treasures: {:?}", treasures);
    treasures.remove(1);
    println!("Treasures: {:?}", treasures);
    println!("Capacity: {}", treasures.capacity());

    // Iter and Closure
    let treasures_iter = vec![100, 200, 300, 400];
    let doubled_treasures: Vec<i32> = treasures_iter.iter().map(|x| x * 2).collect();
    println!(
        "Doubled Treasures: {:?}",
        doubled_treasures.iter().filter(|&&x| x > 200).sum::<i32>()
    );
    
    // Hash Map
    let mut treasure_hash: HashMap<&str, i32> = HashMap::new();
    treasure_hash.insert("Gold", 100);
    treasure_hash.insert("Silver", 200);
    treasure_hash.insert("Diamond", 300);
    if let Some(value) = treasure_hash.get_mut("Gold") {
        *value += 50;
    }
    println!("Treasure Hash: {:?}", treasure_hash);
    
    // Error Handling
    let chest_result: String = match open_chest(false) {
        Some(treasure) => treasure,
        None => "No treasure found".to_string(),
    };
    println!("Chest Result: {}", chest_result);

    let door_result = match open_door(false) {
        Ok(message) => message,
        Err(error) => panic!("Error: {}", error),
    };
    println!("Door Result: {}", door_result);
    
    // Smart Pointer
    let chest = Box::new(10);
    let share_chest = Rc::new(RefCell::new(chest));
    **share_chest.borrow_mut() += 5;
    **share_chest.borrow_mut() += 50;
    println!("Shared Chest Value: {}", **share_chest.borrow());
    
    let chest = 10;
    let share_chest = Rc::new(RefCell::new(chest));
    *share_chest.borrow_mut() += 5;
    *share_chest.borrow_mut() += 50;
    println!("Shared Chest Value: {}", *share_chest.borrow());
    
}

fn test_fn() -> i32 {
    let x = 5;
    let y = 10;
    return x + y;
}

fn longest_map<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
