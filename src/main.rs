use std::{cmp::Ordering, io};
use rand::Rng;

fn main() {
    let mut rng=rand::rng();

    let secret_number=rng.random_range(1..=101);


    println!("The guessing number game:");
    println!("Input the guess :) :-> ");

    let mut guess=String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read");

    let guess:u32=guess.trim().parse().expect("Please type a number! :(");
 

    println!("Your Guess: {}",guess);

    println!("Sceret Number is : {}",secret_number);

    match guess.cmp(&secret_number){
        Ordering::Less => println!("Too Small !!"),
        Ordering::Greater => println!("TOOO BIGG !!"),
        Ordering::Equal => println!("YOUU WINN !!"),
    }

}
