/// 解决方案演示：tokio::sync::Semaphore 通过 RAII 自动释放许可
///
/// `Semaphore::acquire()` 返回 `SemaphorePermit`，
/// 当 `SemaphorePermit` 被 drop 时，许可自动归还。
/// 即使发生错误或提前返回，许可也一定会被释放。
use std::sync::Arc;
use tokio::sync::Semaphore;

/// 模拟连接池：使用 Semaphore 限制最大并发数
struct ConnectionPool {
    semaphore: Arc<Semaphore>,
}

impl ConnectionPool {
    fn new(max_connections: usize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_connections)),
        }
    }

    /// 安全地获取连接并执行操作
    /// SemaphorePermit 在函数返回时自动释放，无论是正常返回还是错误返回
    async fn execute(&self, request_id: usize) -> Result<String, String> {
        println!(
            "[请求{}] 等待获取连接（可用许可: {}）...",
            request_id,
            self.semaphore.available_permits()
        );

        // acquire() 返回 SemaphorePermit，它实现了 Drop
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|e| format!("获取许可失败: {}", e))?;

        println!(
            "[请求{}] 已获取连接（可用许可: {}）",
            request_id,
            self.semaphore.available_permits()
        );

        // 模拟数据库操作
        let result = self.do_work(request_id).await;

        // 无论 do_work 返回 Ok 还是 Err，
        // _permit 都会在这里被 drop，许可自动归还！
        result
    }

    async fn do_work(&self, request_id: usize) -> Result<String, String> {
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        if request_id % 3 == 0 {
            // 模拟失败 —— 但许可仍会被自动释放！
            Err(format!("请求{}: 数据库查询失败！", request_id))
        } else {
            Ok(format!("请求{}: 查询成功", request_id))
        }
    }
}

#[tokio::main]
async fn main() {
    println!("=== 演示：tokio Semaphore 的 RAII 自动释放 ===\n");

    let pool = ConnectionPool::new(3);

    // 发送 9 个请求
    for i in 1..=9 {
        match pool.execute(i).await {
            Ok(result) => println!("  ✓ 结果: {}", result),
            Err(e) => println!("  ✗ 错误: {} （许可已自动归还！）", e),
        }
        println!(
            "  当前可用许可: {}\n",
            pool.semaphore.available_permits()
        );
    }

    println!("最终可用许可: {}", pool.semaphore.available_permits());
    println!("✓ 所有许可都已正确归还，即使有请求失败！");

    // --- 演示并发场景 ---
    println!("\n--- 并发场景演示 ---");
    let pool = Arc::new(ConnectionPool::new(2));
    let mut handles = vec![];

    for i in 1..=6 {
        let pool = Arc::clone(&pool);
        handles.push(tokio::spawn(async move {
            match pool.execute(i).await {
                Ok(result) => println!("  ✓ {}", result),
                Err(e) => println!("  ✗ {}", e),
            }
        }));
    }

    for handle in handles {
        handle.await.unwrap();
    }

    println!(
        "\n并发完成后可用许可: {}",
        pool.semaphore.available_permits()
    );
    println!("✓ 并发场景下许可也全部正确归还！");

    println!("\n=== 总结 ===");
    println!("Rust 的 SemaphorePermit 实现了 Drop trait：");
    println!("  - 正常返回 → 自动释放许可");
    println!("  - 错误返回 → 自动释放许可");
    println!("  - task 被取消 → 自动释放许可");
    println!("  - 惯用写法下，默认不会忘记释放许可（注意：std::mem::forget 可绕过）");
}
