use std::io


use std::str::FromStr;

fn main() {

    println!("Temperature converter");
    println!("select conversion type");

    loop {
        println!("Enter \n 1. C -> F \n 2. F -> C ");

        let mut input = read_line_input();
        let input: u32 = parse_input::<u32>(input); 

        if input == 1 {  
           let mut c = read_line_input(); 
           let c = parse_input::<i32>(c); 

           let f = censius_fahrenheit(c); 

           println!("{c}C -> {f}F");
           break
        } else if input == 2 {  
          let mut f = read_line_input();
          let f = parse_input::<i32>(f);
          
          let c = censius_fahrenheit(f);
          
          println!("{f}F -> {c}C"); 
          break
        } else {  
          continue
        }
    }
    
    
}

fn fahrenheit_censius(f:i32) -> i32 {
    let x:i32 = f - 32;
    let y:i32 = x * 5;
    let ci32 = y/9;
    c
}

fn read_line_input() -> String {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input
}

fn parse_input<T>(raw: &str) -> Option<T>
   where
       T: FromStr,
   {
       match raw.trim().parse() {
           Ok(num) => Some(num),
           Err(_) => {
               println!("You must enter a number");
               None       
           }   
       }
    }

fn censius_fahrenheit(c:i32) -> i32 {   
    let x:i32 = c * 9;
    let y:i32 = x / 5;
    let f:i32 = y + 32;
}

