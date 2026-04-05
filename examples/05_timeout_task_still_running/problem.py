"""
示例: async 超时后任务仍在运行

Python 的 asyncio.wait_for(coro, timeout) 在超时时抛出 TimeoutError，
但如果任务捕获了 CancelledError，它可以继续运行并产生副作用。
"""

import asyncio


# 模拟一个共享状态（比如数据库记录）
database = {"order_status": "pending", "write_count": 0}


async def process_order_catches_cancel(order_id: str):
    """
    危险的任务：捕获 CancelledError 继续执行副作用。
    这是 Python wait_for 的核心问题。
    """
    try:
        print(f"[order-{order_id}] 第1步: 验证订单")
        await asyncio.sleep(0.5)
        database["write_count"] += 1

        print(f"[order-{order_id}] 第2步: 扣减库存")
        await asyncio.sleep(0.5)
        database["write_count"] += 1

        print(f"[order-{order_id}] 第3步: 扣款")
        await asyncio.sleep(0.5)
        database["write_count"] += 1
        database["order_status"] = "payment_deducted"

        print(f"[order-{order_id}] 第4步: 发送确认邮件")
        await asyncio.sleep(0.5)
        database["write_count"] += 1
        database["order_status"] = "confirmed"

    except asyncio.CancelledError:
        # ❌ 捕获取消异常，继续执行"补偿"逻辑
        # 但这里的"补偿"实际上产生了更多副作用
        print(f"[order-{order_id}] 收到取消，但我要先完成当前操作...")
        database["write_count"] += 1
        database["order_status"] = "partially_processed"
        # 没有重新抛出 CancelledError！

    print(f"[order-{order_id}] 任务结束")
    return "partial_success"


async def main():
    print("=== asyncio.wait_for 超时但任务继续运行 ===\n")
    database["order_status"] = "pending"
    database["write_count"] = 0

    try:
        # 设置 1.2 秒超时，但订单处理需要 2 秒
        result = await asyncio.wait_for(
            process_order_catches_cancel("1001"), timeout=1.2
        )
        # ❌ 如果任务吞掉了 CancelledError，wait_for 可能不会抛出 TimeoutError
        # 而是返回任务的"结果"
        print(f"结果: {result}")
    except asyncio.TimeoutError:
        print("超时了！")

    print(f"\n最终数据库状态: {database}")
    print(f"order_status = '{database['order_status']}'")
    print(f"write_count = {database['write_count']}")
    print("\n注意: 即使设置了超时，数据库状态仍然被修改了！")
    print("任务捕获了 CancelledError 并继续执行了副作用操作。")

    print("\n\n=== 总结 ===")
    print("Python asyncio.wait_for 的问题:")
    print("  1. wait_for 超时后调用 task.cancel() 发送 CancelledError")
    print("  2. 但任务可以捕获 CancelledError 继续执行")
    print("  3. 超时后数据库状态可能处于不一致的中间状态")
    print("  4. 调用者以为操作已停止，实际上副作用还在发生")


asyncio.run(main())
