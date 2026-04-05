"""
示例 4: async 任务间共享可变状态 — 隐蔽的时序 bug

在 Python asyncio 中，虽然是单线程，但协程的切换点（await）
会导致"逻辑上的并发"。多个协程读-改-写同一个字典时，
如果中间有 await，状态就可能不一致。

这类 bug 极其难调试：单步执行永远正确，压测才偶尔复现。
"""

import asyncio

# 共享的"库存"状态
inventory: dict[str, int] = {"widget": 10}


async def process_order(order_id: int, item: str, quantity: int):
    """处理订单：检查库存 → 扣减库存"""

    # Step 1: 检查库存
    current = inventory[item]
    if current < quantity:
        print(f"订单 {order_id}: 库存不足 (剩余 {current})")
        return

    # ❌ 关键问题：这个 await 是一个切换点！
    # 在这个 await 期间，其他协程可能已经把库存扣完了
    await asyncio.sleep(0.01)  # 模拟异步 I/O（比如写数据库）

    # Step 2: 扣减库存 — 但此时 inventory[item] 可能已经被别人改了
    inventory[item] = current - quantity  # 用的是过时的 current 值！
    print(f"订单 {order_id}: 成功购买 {quantity} 个 {item}, 剩余 {inventory[item]}")


async def main():
    # 10 个并发订单，每个买 3 个，库存只有 10
    # 正确行为：最多 3 个订单成功（3 × 3 = 9 ≤ 10）
    # 实际行为：可能全部"成功"，库存变成负数
    tasks = [process_order(i, "widget", 3) for i in range(10)]
    await asyncio.gather(*tasks)
    print(f"\n最终库存: {inventory['widget']}")  # 经常是负数！


asyncio.run(main())
