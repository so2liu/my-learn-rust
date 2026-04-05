//! Channel 类型安全演示
//!
//! Rust 的 mpsc::channel::<T>() 是泛型的，
//! 一旦指定了类型 T，就只能发送 T 类型的数据。
//! 发送错误类型会导致编译错误，而不是运行时崩溃。

use std::sync::mpsc;
use std::thread;

/// 定义消息类型——如果需要发送多种数据，必须显式定义枚举
#[derive(Debug)]
enum Message {
    Text(String),
    Number(i64),
    Data { key: String, value: String },
}

fn main() {
    // channel 被指定为 Message 类型，只能发送 Message
    let (tx, rx) = mpsc::channel::<Message>();

    // 生产者线程
    let producer = thread::spawn(move || {
        // 只能发送 Message 枚举的变体，发送其他类型会编译错误
        tx.send(Message::Text("hello".to_string())).unwrap();
        tx.send(Message::Number(42)).unwrap();
        tx.send(Message::Data {
            key: "key".to_string(),
            value: "v".to_string(),
        })
        .unwrap();

        // 以下代码如果取消注释，会产生编译错误：
        // tx.send(42_i32).unwrap();        // 错误：expected `Message`, found `i32`
        // tx.send("raw string").unwrap();   // 错误：expected `Message`, found `&str`
        // tx.send(vec![1, 2, 3]).unwrap();  // 错误：expected `Message`, found `Vec<i32>`
    });

    // 消费者：在主线程中接收
    // 因为类型已确定，可以安全地用 match 处理每种变体
    for msg in rx {
        match msg {
            Message::Text(s) => {
                // s 一定是 String，可以放心调用 .to_uppercase()
                println!("文本消息: {}", s.to_uppercase());
            }
            Message::Number(n) => {
                // n 一定是 i64，可以放心做数学运算
                println!("数字消息: {} * 2 = {}", n, n * 2);
            }
            Message::Data { key, value } => {
                // key 和 value 一定是 String
                println!("数据消息: {} -> {}", key, value);
            }
        }
        // 不需要 isinstance 检查，不需要 try-except
        // 编译器已经保证了所有分支都被处理
    }

    producer.join().unwrap();
    println!("\n所有消息处理完毕，没有运行时类型错误！");
}
