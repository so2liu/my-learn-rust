"""
示例: async 任务取消后资源泄漏

Python 中 task.cancel() 发送 CancelledError，
但任务可以通过 try/except 捕获并吞掉这个异常，
导致任务继续运行、资源永远不会被清理。
"""

import asyncio


class FakeConnection:
    """模拟一个数据库连接"""

    def __init__(self, name: str):
        self.name = name
        self.closed = False
        print(f"[{self.name}] 连接已打开")

    def close(self):
        self.closed = True
        print(f"[{self.name}] 连接已关闭")


async def leaky_worker(conn: FakeConnection):
    """
    这个 worker 捕获了 CancelledError 但没有重新抛出，
    导致取消被"吞掉"，任务继续运行，连接永远不会释放。
    """
    try:
        while True:
            print(f"[{conn.name}] 正在工作...")
            await asyncio.sleep(1)
    except asyncio.CancelledError:
        # ❌ 捕获了 CancelledError 但没有重新抛出
        # 任务不会真正被取消，继续执行下面的代码
        print(f"[{conn.name}] 收到取消请求，但我选择忽略它！")

    # 任务被"取消"后仍然继续运行，做额外的工作
    print(f"[{conn.name}] 我还在运行！继续占用连接...")
    for i in range(3):
        await asyncio.sleep(0.5)
        print(f"[{conn.name}] 取消后第 {i+1} 次操作，连接仍然被占用")

    # 最终任务"自然结束"了，但连接从未被正确关闭
    print(f"[{conn.name}] 任务自然结束，但连接没有被 close()")
    return "我拒绝被取消，最终自己结束了"


async def main():
    conn = FakeConnection("db-pool-1")

    # 启动 leaky_worker
    task = asyncio.create_task(leaky_worker(conn))
    await asyncio.sleep(2)

    # 尝试取消任务
    print("\n--- 发送取消请求 ---")
    task.cancel()

    # 等待任务完成
    try:
        result = await task
    except asyncio.CancelledError:
        print("任务已取消")
    else:
        # ❌ 任务没有真正被取消！因为 CancelledError 被吞掉了
        # 它最终自然返回了结果
        print(f"任务返回了: {result}")

    # 连接没有被关闭
    print(f"\n连接状态: {'已关闭' if conn.closed else '仍然打开 ← 资源泄漏！'}")

    print("\n=== 总结 ===")
    print("Python 的根本问题:")
    print("  1. CancelledError 只是一个异常，可以被 try/except 捕获并吞掉")
    print("  2. 没有编译期保证取消一定会成功")
    print("  3. 没有 RAII — 资源清理依赖程序员手动编写")
    print("  4. task.cancel() 是'请求取消'而非'强制取消'")


# 更真实的场景：
# - 数据库连接池中的连接被取消后不归还 → 连接池耗尽
# - HTTP 请求被取消后，底层 socket 没有关闭 → fd 泄漏
# - 后台写入任务被取消但继续写入 → 数据不一致

asyncio.run(main())
