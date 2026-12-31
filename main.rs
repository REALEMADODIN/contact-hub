use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

const FILE_PATH: &str = "contacts.json";

#[derive(Debug, Serialize, Deserialize)]
struct Person {
    id: u32,
    name: String,
    phone: String,
    is_favorite: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Company {
    id: u32,
    name: String,
    phone: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
enum Contact {
    Person(Person),
    Company(Company),
}

// تعریف Trait سفارشی برای قالب‌بندی و نمایش خلاصه مخاطب
trait Summary {
    fn id(&self) -> u32;
    fn name(&self) -> &str;
    fn summary(&self) -> String;
    fn table_row(&self) -> String;
}

impl Summary for Person {
    fn id(&self) -> u32 {
        self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn summary(&self) -> String {
        let fav = if self.is_favorite { " *" } else { "" };
        format!(
            "[Person] ID: {} | Name: {}{} | Phone: {}",
            self.id, self.name, fav, self.phone
        )
    }

    fn table_row(&self) -> String {
        let display_name = if self.is_favorite {
            format!("{} *", self.name)
        } else {
            self.name.clone()
        };
        format!(
            "{:<4} | {:<8} | {:<20} | {}",
            self.id, "Person", display_name, self.phone
        )
    }
}

impl Summary for Company {
    fn id(&self) -> u32 {
        self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn summary(&self) -> String {
        format!(
            "[Company] ID: {} | Name: {} | Phone: {}",
            self.id, self.name, self.phone
        )
    }

    fn table_row(&self) -> String {
        format!(
            "{:<4} | {:<8} | {:<20} | {}",
            self.id, "Company", self.name, self.phone
        )
    }
}

impl Summary for Contact {
    fn id(&self) -> u32 {
        match self {
            Contact::Person(p) => p.id(),
            Contact::Company(c) => c.id(),
        }
    }

    fn name(&self) -> &str {
        match self {
            Contact::Person(p) => p.name(),
            Contact::Company(c) => c.name(),
        }
    }

    fn summary(&self) -> String {
        match self {
            Contact::Person(p) => p.summary(),
            Contact::Company(c) => c.summary(),
        }
    }

    fn table_row(&self) -> String {
        match self {
            Contact::Person(p) => p.table_row(),
            Contact::Company(c) => c.table_row(),
        }
    }
}

struct ContactBook {
    contacts: Vec<Contact>,
    next_id: u32,
}

impl ContactBook {
    fn new() -> Self {
        Self {
            contacts: Vec::new(),
            next_id: 1,
        }
    }

    // بخش امتیازی: خواندن مخاطبین از فایل JSON
    fn load_from_file(path: &str) -> Self {
        if !Path::new(path).exists() {
            return Self::new();
        }

        match fs::read_to_string(path) {
            Ok(content) => match serde_json::from_str::<Vec<Contact>>(&content) {
                Ok(contacts) => {
                    let max_id = match contacts.iter().map(|c| c.id()).max() {
                        Some(m) => m,
                        None => 0,
                    };
                    println!("Loaded {} contact(s) from {}.", contacts.len(), path);
                    Self {
                        contacts,
                        next_id: max_id.saturating_add(1),
                    }
                }
                Err(e) => {
                    println!("Warning: Could not parse {} ({}). Starting empty.", path, e);
                    Self::new()
                }
            },
            Err(e) => {
                println!("Warning: Could not read {} ({}). Starting empty.", path, e);
                Self::new()
            }
        }
    }

    // بخش امتیازی: ذخیره مخاطبین در فایل JSON
    fn save_to_file(&self, path: &str) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&self.contacts)
            .map_err(|e| format!("Failed to serialize contacts: {}", e))?;
        fs::write(path, json).map_err(|e| format!("Failed to write file {}: {}", path, e))
    }

    // 1. افزودن مخاطب
    fn add_person(&mut self, name: String, phone: String) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.contacts.push(Contact::Person(Person {
            id,
            name,
            phone,
            is_favorite: false,
        }));
        id
    }

    fn add_company(&mut self, name: String, phone: String) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.contacts.push(Contact::Company(Company { id, name, phone }));
        id
    }

    // 2. نمایش مخاطبین
    fn display_all(&self) {
        if self.contacts.is_empty() {
            println!("No contacts found.");
            return;
        }
        let refs: Vec<&Contact> = self.contacts.iter().collect();
        Self::print_table(&refs);
    }

    fn print_table(items: &[&Contact]) {
        println!("{:<4} | {:<8} | {:<20} | {}", "ID", "Type", "Name", "Phone");
        println!("{}", "-".repeat(52));
        for contact in items {
            println!("{}", contact.table_row());
        }
    }

    // 3. جستجوی مخاطب (غیرحساس به بزرگی و کوچکی حروف)
    fn search_by_name(&self, query: &str) -> Vec<&Contact> {
        let q = query.to_lowercase();
        self.contacts
            .iter()
            .filter(|c| c.name().to_lowercase().contains(&q))
            .collect()
    }

    // یافتن مخاطب با ID (فقط خواندنی)
    fn find_by_id(&self, id: u32) -> Option<&Contact> {
        self.contacts.iter().find(|c| c.id() == id)
    }

    // 4. ویرایش مخاطب
    fn edit_contact(
        &mut self,
        id: u32,
        new_name: Option<String>,
        new_phone: Option<String>,
    ) -> Result<(), String> {
        let contact = self
            .contacts
            .iter_mut()
            .find(|c| c.id() == id)
            .ok_or_else(|| format!("Contact with ID {} not found.", id))?;

        match contact {
            Contact::Person(p) => {
                if let Some(n) = new_name {
                    p.name = n;
                }
                if let Some(ph) = new_phone {
                    p.phone = ph;
                }
            }
            Contact::Company(c) => {
                if let Some(n) = new_name {
                    c.name = n;
                }
                if let Some(ph) = new_phone {
                    c.phone = ph;
                }
            }
        }
        Ok(())
    }

    // 5. حذف مخاطب
    fn delete_contact(&mut self, id: u32) -> Result<Contact, String> {
        match self.contacts.iter().position(|c| c.id() == id) {
            Some(index) => Ok(self.contacts.remove(index)),
            None => Err(format!("Contact with ID {} not found.", id)),
        }
    }

    // 6. افزودن به لیست مورد علاقه
    fn add_to_favorites(&mut self, id: u32) -> Result<(), String> {
        let contact = self
            .contacts
            .iter_mut()
            .find(|c| c.id() == id)
            .ok_or_else(|| format!("Contact with ID {} not found.", id))?;

        match contact {
            Contact::Person(p) => {
                if p.is_favorite {
                    Err(format!("'{}' is already in favorites.", p.name))
                } else {
                    p.is_favorite = true;
                    Ok(())
                }
            }
            Contact::Company(_) => Err("Companies cannot be added to favorites.".to_string()),
        }
    }

    // 7. حذف از لیست مورد علاقه
    fn remove_from_favorites(&mut self, id: u32) -> Result<(), String> {
        let contact = self
            .contacts
            .iter_mut()
            .find(|c| c.id() == id)
            .ok_or_else(|| format!("Contact with ID {} not found.", id))?;

        match contact {
            Contact::Person(p) => {
                if !p.is_favorite {
                    Err(format!("'{}' is not in favorites.", p.name))
                } else {
                    p.is_favorite = false;
                    Ok(())
                }
            }
            Contact::Company(_) => Err("Companies do not support favorites.".to_string()),
        }
    }
}

// توابع کمکی برای خواندن امن ورودی (مدیریت EOF و بدون panic/unwrap)
fn read_input(prompt: &str) -> Result<Option<String>, String> {
    print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut input = String::new();
    let bytes = io::stdin()
        .read_line(&mut input)
        .map_err(|e| format!("Failed to read input: {}", e))?;
    if bytes == 0 {
        Ok(None)
    } else {
        Ok(Some(input.trim().to_string()))
    }
}

fn read_non_empty(prompt: &str) -> Result<String, String> {
    match read_input(prompt)? {
        Some(val) if !val.is_empty() => Ok(val),
        Some(_) => Err("Input cannot be empty.".to_string()),
        None => Err("Input cancelled (end of input).".to_string()),
    }
}

fn read_u32(prompt: &str) -> Result<u32, String> {
    let val = read_non_empty(prompt)?;
    val.parse::<u32>()
        .map_err(|_| format!("Invalid number: '{}'. Please enter a valid positive integer.", val))
}

fn print_menu() {
    println!("\n===== ContactHub =====");
    println!("1. Add Contact");
    println!("2. Display Contacts");
    println!("3. Search Contact");
    println!("4. Edit Contact");
    println!("5. Delete Contact");
    println!("6. Add to Favorites");
    println!("7. Remove from Favorites");
    println!("8. Exit");
}

fn main() {
    let mut book = ContactBook::load_from_file(FILE_PATH);

    loop {
        print_menu();
        let choice = match read_input("Enter your choice: ") {
            Ok(Some(c)) => c,
            Ok(None) => {
                println!("\nEnd of input reached. Saving and exiting...");
                if let Err(e) = book.save_to_file(FILE_PATH) {
                    println!("Warning: {}", e);
                }
                break;
            }
            Err(e) => {
                println!("Error: {}", e);
                continue;
            }
        };

        match choice.as_str() {
            "1" => {
                println!("Select contact type: 1. Person | 2. Company");
                let ctype = match read_input("Type (1/2): ") {
                    Ok(Some(t)) => t,
                    Ok(None) => {
                        println!("Input cancelled.");
                        continue;
                    }
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };

                if ctype != "1" && ctype != "2" {
                    println!("Invalid contact type. Returning to menu.");
                    continue;
                }

                let name = match read_non_empty("Enter name: ") {
                    Ok(n) => n,
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };

                let phone = match read_non_empty("Enter phone: ") {
                    Ok(p) => p,
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };

                let id = if ctype == "1" {
                    book.add_person(name, phone)
                } else {
                    book.add_company(name, phone)
                };
                println!("Contact added successfully with ID {}.", id);
            }
            "2" => {
                book.display_all();
            }
            "3" => {
                let query = match read_non_empty("Enter name to search: ") {
                    Ok(q) => q,
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };

                let results = book.search_by_name(&query);
                if results.is_empty() {
                    println!("No contacts found matching '{}'.", query);
                } else {
                    ContactBook::print_table(&results);
                }
            }
            "4" => {
                let id = match read_u32("Enter contact ID to edit: ") {
                    Ok(id) => id,
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };

                match book.find_by_id(id) {
                    Some(contact) => println!("Current info: {}", contact.summary()),
                    None => {
                        println!("Contact with ID {} not found.", id);
                        continue;
                    }
                }

                let name_input = match read_input("Enter new name (leave empty to keep current): ") {
                    Ok(Some(s)) => s,
                    Ok(None) => {
                        println!("Input cancelled.");
                        continue;
                    }
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };
                let phone_input = match read_input("Enter new phone (leave empty to keep current): ") {
                    Ok(Some(s)) => s,
                    Ok(None) => {
                        println!("Input cancelled.");
                        continue;
                    }
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };

                let new_name = if name_input.is_empty() { None } else { Some(name_input) };
                let new_phone = if phone_input.is_empty() { None } else { Some(phone_input) };

                match book.edit_contact(id, new_name, new_phone) {
                    Ok(()) => println!("Contact updated successfully."),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "5" => {
                let id = match read_u32("Enter contact ID to delete: ") {
                    Ok(id) => id,
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };

                match book.delete_contact(id) {
                    Ok(removed) => println!("Deleted: {}", removed.summary()),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "6" => {
                let id = match read_u32("Enter Person ID to add to favorites: ") {
                    Ok(id) => id,
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };

                match book.add_to_favorites(id) {
                    Ok(()) => println!("Contact {} added to favorites.", id),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "7" => {
                let id = match read_u32("Enter Person ID to remove from favorites: ") {
                    Ok(id) => id,
                    Err(e) => {
                        println!("Error: {}", e);
                        continue;
                    }
                };

                match book.remove_from_favorites(id) {
                    Ok(()) => println!("Contact {} removed from favorites.", id),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "8" => {
                match book.save_to_file(FILE_PATH) {
                    Ok(()) => println!("Contacts saved to {}. Goodbye!", FILE_PATH),
                    Err(e) => println!("Warning: {}", e),
                }
                break;
            }
            _ => {
                println!("Invalid choice. Please enter a number between 1 and 8.");
            }
        }
    }
}