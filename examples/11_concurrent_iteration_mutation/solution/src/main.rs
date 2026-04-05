//! 并发迭代时修改集合——编译时阻止
//!
//! Rust 的 borrow checker 阻止同时持有 `&` (迭代器/不可变借用)
//! 和 `&mut` (修改/可变借用)。这类 bug 在编译阶段就被消灭。

use std::collections::HashMap;

fn main() {
    // ============================================================
    // 示例1：HashMap 迭代时不能修改
    // ============================================================
    println!("=== HashMap：安全的过滤方式 ===");

    let mut users: HashMap<u32, String> = HashMap::from([
        (1, "Alice".to_string()),
        (2, "Bob".to_string()),
        (3, "Charlie".to_string()),
    ]);
    println!("原始: {:?}", users);

    // 以下代码无法编译——borrow checker 阻止了：
    //
    // for (id, name) in users.iter() {   // 不可变借用 &users
    //     if name == "Bob" {
    //         users.remove(id);           // 可变借用 &mut users -> 编译错误！
    //     }
    // }
    // 错误信息：cannot borrow `users` as mutable because it is also borrowed as immutable

    // 正确做法：用 retain 方法，语义清晰且安全
    users.retain(|_id, name| name != "Bob");
    println!("删除 Bob 后: {:?}", users);

    // ============================================================
    // 示例2：Vec 过滤——不会静默产生错误结果
    // ============================================================
    println!("\n=== Vec：安全的过滤方式 ===");

    let mut numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    println!("原始: {:?}", numbers);

    // 以下代码无法编译：
    //
    // for (i, n) in numbers.iter().enumerate() {  // 不可变借用
    //     if n % 2 == 0 {
    //         numbers.remove(i);  // 可变借用 -> 编译错误！
    //     }
    // }

    // 正确做法1：retain——就地过滤
    numbers.retain(|n| n % 2 != 0);
    println!("删除偶数后: {:?}", numbers);

    // 正确做法2：用 iter + filter + collect 创建新集合
    let all_numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let odds: Vec<i32> = all_numbers.iter().filter(|&&n| n % 2 != 0).copied().collect();
    println!("filter+collect: {:?}", odds);

    // ============================================================
    // 示例3：迭代时添加元素——同样被阻止
    // ============================================================
    println!("\n=== Vec：迭代时添加元素 ===");

    let mut items = vec!["a", "b", "c"];
    println!("原始: {:?}", items);

    // 以下代码无法编译：
    //
    // for item in items.iter() {     // 不可变借用
    //     if *item == "b" {
    //         items.push("new");     // 可变借用 -> 编译错误！
    //     }
    // }

    // 正确做法：先收集要添加的元素，再统一添加
    let to_add: Vec<&str> = items
        .iter()
        .filter(|&&item| item == "b")
        .map(|_| "new")
        .collect();
    items.extend(to_add);
    println!("添加元素后: {:?}", items);

    // ============================================================
    // 示例4：展示编译器的错误信息
    // ============================================================
    println!("\n=== 编译器会给出的错误信息示例 ===");
    println!("如果尝试在迭代时修改集合，编译器会报：");
    println!("  error[E0502]: cannot borrow `vec` as mutable because");
    println!("  it is also borrowed as immutable");
    println!("这个错误在编译时就出现，不会产生任何运行时 bug！");

    println!("\n总结：Rust 的 borrow checker 在编译时阻止了迭代时修改集合，");
    println!("无论是 HashMap、Vec 还是其他集合类型，都不会出现 Python 中的");
    println!("RuntimeError 或静默错误结果。");
}
