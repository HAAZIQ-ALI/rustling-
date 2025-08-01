fn main() {
       let mut a: [i32; 100] = [0; 100]; // start with 100 zeroes
    a[0] = 22;
    a[1] = 19;
    a[2] = 7;
    a[3] = 6;


    if a.len() >= 100 {
        println!("Wow, that's a big array!");
    } else {
        println!("Meh, I eat arrays like that for breakfast.");
        panic!("Array not big enough, more elements needed");
    }
}
