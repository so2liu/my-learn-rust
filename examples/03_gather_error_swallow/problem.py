"""
示例: asyncio.gather 吞掉异常

asyncio.gather 有两种模式，都有坑：

模式 1 (默认): 一个任务抛异常 → 异常传播，但其他任务继续运行（资源泄漏）
模式 2 (return_exceptions=True): 异常变成返回值混在结果里，类型变成 list[T | Exception]

两种模式都很容易导致"以为成功了，其实有任务失败了"。
"""

import asyncio


async def fetch_price(item: str) -> float:
    await asyncio.sleep(0.1)
    if item == "widget_b":
        raise ValueError(f"商品 {item} 已下架")
    return 9.99


async def main():
    items = ["widget_a", "widget_b", "widget_c"]

    # ❌ 模式 2: return_exceptions=True
    # 异常变成普通值，混在结果列表里
    results = await asyncio.gather(
        *[fetch_price(item) for item in items],
        return_exceptions=True,
    )

    # results = [9.99, ValueError("商品 widget_b 已下架"), 9.99]
    # 注意：results 的类型是 list[float | BaseException]
    # 但如果你不检查每一个元素，异常就被静默吞掉了

    total = sum(results)  # ❌ TypeError! 但只在运行时发现
    # 更隐蔽的情况：如果异常也是数字类型，甚至不会报错，只是结果错了

    print(f"总价: {total}")


asyncio.run(main())
