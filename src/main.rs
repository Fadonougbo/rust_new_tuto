use std::env;

use std::io;
use std::io::Write;


fn main() {

    let args=env::args();

    let mut text=String::new();

    println!("Donne ton nom2");

   let res= io::stdin()
    .read_line(&mut text);

    if let Err(_)=res {

    }

    for arg in  args {
        
        println!(" salut {arg} from rust");
    }

    println!("{text}");

    // dbg!(args);

}
