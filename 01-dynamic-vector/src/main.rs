mod modules;

fn main() {
    // println!("Hello, world!");
    let mut vec = modules::my_vec::MyVec::<i32>::new();
    vec.push(4);
    vec.push(5);
    println!("{:?}", vec.get_length());
}
