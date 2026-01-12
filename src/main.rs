use std::{cmp::Ordering, io};
use rand::Rng;
use colored::*;

fn main() {
    //rng number
    let mut rng=rand::rng();
    let secret_number=rng.random_range(1..=101);
    

    println!("The guessing number game:");

    loop{
        //input guess
        let mut guess=String::new();
        println!("Your Guess: {}",guess);

        //input
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read");

        //parser(convert to unsigned int)
        let guess:u32=match guess.trim().parse(){
            Ok(num)=>num,
            Err(_)=> continue,
        };

        println!("Sceret Number is : {}",secret_number);


        //comparison
        match guess.cmp(&secret_number){
            Ordering::Less => println!("{}","Too Small !!".red()),
            Ordering::Greater => println!("{}","TOOO BIGG !!".red()),
            Ordering::Equal => {
                println!("{}","YOUU WINN !!".green());
                break;
            }
        }
    }
}
