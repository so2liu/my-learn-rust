"""
示例: async Stream 没有背压 — 生产者淹没消费者

Python 的 async generator + async for 没有内置的背压机制。
如果生产者产出数据的速度远快于消费者处理的速度，
数据会在内存中无限堆积，最终 OOM。

这个例子展示了一个快速生产者和慢速消费者的场景。
"""

import asyncio
import sys


async def fast_producer():
    """
    快速的数据生产者。

    async generator 在 yield 之后会暂停，
    等待消费者调用 __anext__() 才继续执行。
    所以看起来它天然有"一对一"的背压？

    实际上不是！问题出在：
    1. 如果你用 asyncio.Queue（无界）做中间层，就没有背压
    2. 如果你用 asyncio.gather 同时启动多个生产者，数据会堆积
    3. 真实场景中，生产者和消费者通常通过 Queue 解耦
    """
    for i in range(20):
        print(f"[生产者] 产出 {i}")
        await asyncio.sleep(0.01)  # 生产很快：10ms
        yield i


async def slow_consumer(item: int):
    """慢速的消费者，处理每个 item 需要 500ms"""
    await asyncio.sleep(0.5)
    print(f"[消费者] 处理完 {item}")


async def demo_no_backpressure():
    """
    使用无界 Queue 解耦生产者和消费者 — 没有背压！
    """
    queue: asyncio.Queue[int | None] = asyncio.Queue()  # ❌ 无界队列！

    async def producer():
        for i in range(20):
            await queue.put(i)
            print(f"[生产者] 放入 {i}，队列大小: {queue.qsize()}")
            await asyncio.sleep(0.01)  # 生产很快
        await queue.put(None)  # 哨兵值，表示结束

    async def consumer():
        processed = 0
        while True:
            item = await queue.get()
            if item is None:
                break
            # 注意：当消费者在处理时，生产者仍在疯狂往队列里塞数据
            await asyncio.sleep(0.5)  # 消费很慢
            processed += 1
            print(f"[消费者] 处理完 {item}，队列大小: {queue.qsize()}")
        print(f"[消费者] 共处理 {processed} 个 item")

    print("=== 无界队列：没有背压 ===")
    print("观察队列大小如何快速增长...\n")
    await asyncio.gather(producer(), consumer())
    # 结果：生产者瞬间把 20 个 item 塞进队列，
    # 消费者慢慢处理，队列大小一度达到 ~20


async def demo_bounded_queue():
    """
    使用有界 Queue — Python 的手动背压方案

    asyncio.Queue(maxsize=3) 可以限制队列大小，
    但这需要开发者主动选择，Python 不会提醒你。
    """
    queue: asyncio.Queue[int | None] = asyncio.Queue(maxsize=3)  # 有界队列

    async def producer():
        for i in range(20):
            await queue.put(i)  # 队列满时会 await 等待
            print(f"[生产者] 放入 {i}，队列大小: {queue.qsize()}")

    async def consumer():
        processed = 0
        while True:
            item = await queue.get()
            if item is None:
                break
            await asyncio.sleep(0.5)
            processed += 1
            print(f"[消费者] 处理完 {item}，队列大小: {queue.qsize()}")
        print(f"[消费者] 共处理 {processed} 个 item")

    print("\n=== 有界队列：手动背压 ===")
    print("但你必须主动选择用有界队列，Python 不会提醒你\n")
    await asyncio.gather(producer(), consumer())


async def main():
    await demo_no_backpressure()
    await demo_bounded_queue()


# Python 的问题总结：
# 1. asyncio.Queue() 默认是无界的 — 没有背压
# 2. 开发者必须主动选择 Queue(maxsize=N) 来获得背压
# 3. async generator 的"一个一个 yield"看似有背压，
#    但一旦引入 Queue 或并发生产者，背压就消失了
# 4. 内存使用量没有任何上限保护

asyncio.run(main())
