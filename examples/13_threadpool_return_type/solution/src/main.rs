//! 线程池返回值类型安全演示
//!
//! Rust 的 thread::spawn 返回 JoinHandle<T>，
//! 其中 T 是闭包的返回类型。类型信息被完整保留，
//! 不同返回类型的 JoinHandle 不能混用。

use std::thread;

/// 用户资料结构体——类型明确，字段不可随意访问
#[derive(Debug)]
struct UserProfile {
    id: u32,
    name: String,
    age: u32,
}

fn fetch_user_name(user_id: u32) -> String {
    format!("用户_{}", user_id)
}

fn fetch_user_age(user_id: u32) -> u32 {
    25 + user_id
}

fn fetch_user_profile(user_id: u32) -> UserProfile {
    UserProfile {
        id: user_id,
        name: format!("用户_{}", user_id),
        age: 25 + user_id,
    }
}

fn main() {
    // 每个 JoinHandle 都带有精确的返回类型
    let handle_name: thread::JoinHandle<String> = thread::spawn(|| fetch_user_name(1));

    let handle_age: thread::JoinHandle<u32> = thread::spawn(|| fetch_user_age(1));

    let handle_profile: thread::JoinHandle<UserProfile> = thread::spawn(|| fetch_user_profile(1));

    // .join() 返回 Result<T, ...>，T 与闭包返回类型一致
    let name: String = handle_name.join().unwrap();
    let age: u32 = handle_age.join().unwrap();
    let profile: UserProfile = handle_profile.join().unwrap();

    println!("用户名: {}", name);
    println!("年龄: {}", age);
    println!("资料: {:?}", profile);

    // 以下代码如果取消注释，会产生编译错误：

    // 错误：u32 没有字符串拼接操作
    // let greeting = "你好, ".to_string() + age;
    // 编译错误：expected `&str`, found `u32`

    // 错误：String 不能用下标访问
    // let user_id = name["id"];
    // 编译错误：the type `str` cannot be indexed by `&str`

    // 错误：不同类型的 JoinHandle 不能放进同一个 Vec
    // let handles = vec![handle_name, handle_age, handle_profile];
    // 编译错误：expected `String`, found `u32`

    // 正确的拼接方式——编译器强制你做类型转换
    let greeting = format!("你好, {}", name);
    println!("{}", greeting);

    // 正确的字段访问——只有 UserProfile 才有这些字段
    println!("用户ID: {}, 姓名: {}, 年龄: {}", profile.id, profile.name, profile.age);

    println!("\n所有线程返回值类型安全，没有运行时类型错误！");
}
