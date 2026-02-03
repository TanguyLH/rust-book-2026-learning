fn main() {
    let mut s = String::from("hello");

    s.push_str(", world!");

    println!("{s}");

    s = String::from("Car");

    let len = s.len();
    let cap = s.capacity();
    println!("len: {len} cap: {cap} string: {s}");
}
