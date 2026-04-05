"""
问题演示：Semaphore 忘记 release 导致资源耗尽

模拟一个连接池场景：使用 Semaphore 限制最大并发连接数。
如果在异常路径中忘记 release()，信号量的计数永远不会恢复，
最终导致所有许可被耗尽，新请求永远无法获取连接。
"""

import asyncio
import random


class ConnectionPool:
    """
    一个有问题的连接池实现：
    使用 Semaphore 限制最大并发连接数为 3。
    """

    def __init__(self, max_connections: int = 3):
        self.semaphore = asyncio.Semaphore(max_connections)
        self.max_connections = max_connections

    async def get_connection(self, request_id: int) -> str:
        """
        获取连接 —— 不安全的方式：
        如果 do_work 抛出异常，semaphore 永远不会被 release。
        """
        print(f"[请求{request_id}] 等待获取连接...")
        await self.semaphore.acquire()
        print(f"[请求{request_id}] 已获取连接（剩余许可: ~{self.semaphore._value}）")

        # 模拟数据库操作，可能抛出异常
        result = await self.do_work(request_id)

        # ❌ 如果 do_work 抛出异常，这行永远不会执行！
        self.semaphore.release()
        print(f"[请求{request_id}] 已释放连接")
        return result

    async def do_work(self, request_id: int) -> str:
        """模拟数据库操作，有一定概率失败"""
        await asyncio.sleep(0.1)
        if request_id % 3 == 0:  # 每第3个请求失败
            raise RuntimeError(f"请求{request_id}: 数据库查询失败！")
        return f"请求{request_id}: 查询成功"


async def main():
    print("=== 演示：Semaphore 忘记 release 导致资源耗尽 ===\n")
    pool = ConnectionPool(max_connections=3)

    async def handle_request(request_id: int):
        try:
            result = await pool.get_connection(request_id)
            print(f"  结果: {result}")
        except RuntimeError as e:
            # 异常被捕获了，但 semaphore 没有被 release！
            print(f"  ❌ 错误: {e}")
            print(f"  ⚠️  信号量未释放！剩余许可: ~{pool.semaphore._value}")

    # 发送 9 个请求
    for i in range(1, 10):
        await handle_request(i)

    print(f"\n最终信号量状态: ~{pool.semaphore._value}")
    print("❌ 信号量许可已泄漏！")

    # 实际演示阻塞：尝试再获取一个连接，会超时
    print("\n--- 尝试获取新连接（将超时） ---")
    try:
        await asyncio.wait_for(pool.get_connection(99), timeout=2.0)
    except asyncio.TimeoutError:
        print("  ❌ 超时！所有许可已被泄漏，新请求无法获取连接！")

    print("\n--- 正确做法 ---")
    print("   async with semaphore:")
    print("       # 异常时也会自动 release")
    print("   但问题是：Python 不会强制你使用 async with！")


if __name__ == "__main__":
    asyncio.run(main())
