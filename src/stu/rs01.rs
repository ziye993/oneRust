// 华氏温度和摄氏度转换 demo
use std::io;

fn main() {
    loop {
        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input).expect("Failed to read line");
        let  user_input: f64 =match user_input.trim().parse(){
            Ok(num)=>num,
            Err(_)=>continue
        };
        let temperature: f64 =  user_input   * (5f64 / 9f64) + 32f64;
        println!("Temperature: {}", temperature);
    }

}
