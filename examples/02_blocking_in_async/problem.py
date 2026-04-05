"""
示例: 在 async 函数中误用阻塞调用

这是 Python async 开发者最常犯的错误之一：
在 async 函数里调用了同步阻塞的函数，
整个事件循环被卡住，所有其他协程都无法执行。

Python 不会给你任何警告。
"""

import asyncio
import time


async def fast_task():
    """这个任务本应很快完成"""
    print("[fast] 开始")
    await asyncio.sleep(0.1)
    print("[fast] 完成")


async def slow_task():
    """这个任务里误用了阻塞调用"""
    print("[slow] 开始")

    # ❌ time.sleep 是阻塞调用！
    # 它会卡住整个事件循环 3 秒
    # 在这 3 秒内，fast_task 也无法执行
    time.sleep(3)
    # 正确写法应该是: await asyncio.sleep(3)

    print("[slow] 完成")


async def main():
    start = time.time()

    # 期望：两个任务并发执行，总时间 ≈ 3 秒
    # 实际：slow_task 阻塞了事件循环，总时间 ≈ 3.1 秒
    # 而且 fast_task 是在 slow_task 完成之后才执行的！
    await asyncio.gather(fast_task(), slow_task())

    elapsed = time.time() - start
    print(f"\n总耗时: {elapsed:.1f}s")
    # 输出顺序会是：
    # [fast] 开始
    # [slow] 开始
    # [slow] 完成 ← slow 先完成！因为 fast 被卡住了
    # [fast] 完成


# 更真实的场景：
# - requests.get() 代替 aiohttp（HTTP 请求阻塞事件循环）
# - open().read() 代替 aiofiles（文件读写阻塞事件循环）
# - json.loads(huge_string) （CPU 密集计算阻塞事件循环）
# - pandas/numpy 计算（同上）
#
# Python 不区分"同步函数"和"异步函数"的调用方式，
# 你可以在 async 函数里随意调用同步函数，零警告。

asyncio.run(main())
