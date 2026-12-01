// 第 n 个 斐波那契数
use std::io;

fn main() {
    let mut user_n: String = String::from("");
    io::stdin()
        .read_line(&mut user_n)
        .expect("Failed to read line");
    let user_n: i32 = user_n.trim().parse().expect("Not a number");
    let mut current_n: i32 = 0;
    let mut origin_arr: [i32;3] = [1, 1, 0];
    while current_n < user_n + 1 {
        let compu_value:i32 = origin_arr[0] + origin_arr[1];
        for item in (0..3).rev() {
            println!("{}",item);
            if item!=0{
                origin_arr[item] = origin_arr[item-1] ;
            }else{
                origin_arr[item] = compu_value
            }
        }
        current_n+=1;
    }
    println!("first F:{}",origin_arr[0])
}
