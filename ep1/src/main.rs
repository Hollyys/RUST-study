macro_rules! twice {
    ($x:expr) => {
        $x + $x
    };
}

fn main() {
    let a = twice!(5);
    println!("{a}");

    a = "a";
    b = "b";
    c = "c";
    
    println!("{}", a);
    println!("{} {} {}", a, b, c);
    // let v = vec![1, 2, 3, 4, 5];
}
