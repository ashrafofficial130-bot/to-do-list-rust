use std::clone;
use std::io;
use std::fs;
use std::process::Command;
use std::process::exit;
use std::string;




fn read_file(path : &String) -> String{
    let file : String = fs::read_to_string(&path).expect("failed read!");
    file
}
fn show_tasks(path : &String){
    Command::new("clear").status();
    let mut i : usize = 1;
    let t : String = read_file(&path);
    for line in  t.lines(){
        println!("{} -> {}", i, line);
        i = i+1;
    }
    println!(" --------> (x to exit)");
    let mut input = String::new();
    loop {
        io::stdin().read_line(&mut input).expect("failed rread!");
        if input.trim() == "x"{
            break;
        }
        input.clear();
        
    }
    mai_n(path);
}
fn create_file(path : &String){
   fs::write(&path, String::new()).expect("faild create new file!");
}
fn cheak_File(path : &String){
    if fs::exists(&path).expect("faild find file!"){

    }else {
        create_file(&path);
    }
}
fn add_Task(path : &String){
    Command::new("clear").status();
    println!("Add Tasks:");
    println!("(-x) to exit!");
    loop{
        println!("------>");
        let mut input  = String::new();
        io::stdin().read_line(&mut input).expect("faild read input!");
        if input.trim() == "-x"{
            break;
        }
        let mut list = read_file(&path);
        
        list = format!("{}\n{}", list, input);
        fs::write(&path, list.trim());
        println!("Added!");
    }
    mai_n(&path);
}
fn remove_Task(path : &String){
    Command::new("clear").status();
    let mut i : usize = 1;
    let t : String = read_file(&path);
    for line in  t.lines(){
        println!("{} -> {}", i, line);
        i = i+1;
    }
   
    
    println!("enter a number of line you want removed :");
    
    let list = read_file(&path);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed!");
    let mut x:i128 = input.trim().parse::<i128>().expect("failed!");
    let mut  lines : Vec<String> = Vec::new();
    for n in list.lines(){
        lines.push(n.to_string());
    }
    let mut y : usize = (x-1) as usize;
    if y <= list.len(){
        let mut finalStr = String::new();
        lines.remove(y);
        for n in &lines{
            finalStr += n;
            finalStr += "\n";
        }
        fs::write(&path, &finalStr);
        show_tasks(&path);
    }
   mai_n(&path);
}
fn Remove_All(path : &String){
    fs::write(&path, " ");
    mai_n(&path);
}
fn mai_n(path : &String){
    Command::new("clear").status();
    println!(" 1 -> Show Tasks");
    println!(" 2 -> Add Task");
    println!(" 3 -> Remove Task");
    println!(" 4 -> Romove All");
    println!(" x -> Exit");
    println!(" ----> ");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap(); 
    if input.trim() == "1"{
        show_tasks(&path);
    }else if input.trim() == "2"{
        add_Task(&path);
    }
    else if input.trim() == "3"{
        remove_Task(&path);
    }else if input.trim() == "4"{
        Remove_All(&path);
    }else if input.trim() == "x"{
        Command::new("clear").status();
        exit(0);
    }else{
        mai_n(&path);
    }

}
fn main(){
    let mut path = String::from("Tasks.txt");
    cheak_File(&path);
    mai_n(&path);
}