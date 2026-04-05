//! 示例: Rust 的 Result 类型让你无法忽略错误
//!
//! 在 Rust 中，并发任务的错误通过 Result<T, E> 返回。
//! 你必须显式处理每一个 Result，否则编译器会警告你。
//! 不存在"异常混在正常值里被静默吞掉"的可能。

use tokio::task::JoinHandle;

async fn fetch_price(item: &str) -> Result<f64, String> {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    if item == "widget_b" {
        return Err(format!("商品 {item} 已下架"));
    }
    Ok(9.99)
}

#[tokio::main]
async fn main() {
    let items = vec!["widget_a", "widget_b", "widget_c"];

    // 启动并发任务
    let handles: Vec<JoinHandle<Result<f64, String>>> = items
        .iter()
        .map(|&item| {
            let item = item.to_string();
            tokio::spawn(async move { fetch_price(&item).await })
        })
        .collect();

    // 收集结果 —— 每一个都是 Result，你必须处理它
    let mut total = 0.0;
    for (i, handle) in handles.into_iter().enumerate() {
        match handle.await.unwrap() {
            Ok(price) => {
                println!("{}: 价格 {price}", items[i]);
                total += price;
            }
            Err(e) => {
                // ❌ 如果你不写这个 Err 分支，编译器会警告：
                // "non-exhaustive patterns: `Err(_)` not covered"
                println!("{}: 失败 - {e}", items[i]);
            }
        }
    }

    // total 只包含成功的结果，不会意外包含错误
    println!("总价: {total}");

    // ========================================
    // 更简洁的写法：用 collect 把 Vec<Result> 转成 Result<Vec>
    // 任何一个失败就立即返回错误，不可能遗漏
    // ========================================
    // let prices: Result<Vec<f64>, String> = results.into_iter().collect();
}
