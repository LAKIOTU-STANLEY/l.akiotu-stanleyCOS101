use std::io::Read;
use std::fs;
use std::io;

fn main(){
    let mut input_1  = String::new();
    let mut admin = String::new();
    let mut project = String::new();    
    let mut employee = String::new();
    let mut customer = String::new();
    let mut vendor = String::new();


    let mut admin_file = fs::File::open("globacom_dbase.sql").unwrap();
    admin_file.read_to_string(&mut admin).expect(" ");
    let mut project_file = fs::File::open("project.sql").unwrap();
    project_file.read_to_string(&mut project).expect("");
    let mut employee_file = fs::File::open("staff.sql").unwrap();
    employee_file.read_to_string(&mut employee).expect("");
    let mut customer_file = fs::File::open("customer.sql").unwrap();
    customer_file.read_to_string(&mut customer).expect("");
    let mut vendor_file = fs::File::open("dataplan.sql").unwrap();
    vendor_file.read_to_string(&mut vendor).expect("");

    println!("Welcome to Globacom LTD");
    println!("Choose an option");
    println!("
        1. Administrator
        2. Project Manager
        3. Employee
        4. Customer
        5. Vendor    ");

    io::stdin().read_line(&mut input_1).expect("");
    let option:u8 = input_1.trim().parse().expect("");

    match option {
        1 => {
            println!("{}", admin );
        }
        2=> {
            println!("{}", project );
        }
        3 => {
            println!("{}", employee );
        }
        4 => {
            println!("{}", customer );
        }
        5 => {
            println!("{}", vendor );
        }
        _ => {
            println!("Please enter valid input");
        }
    }


}