"""
示例: select 竞争后"输家"继续运行

Python 的 asyncio.wait(return_when=FIRST_COMPLETED) 返回第一个完成的任务，
但其他任务仍然在后台继续运行，消耗 CPU、网络、内存等资源。
你必须手动取消它们，否则就是资源泄漏。
"""

import asyncio


async def call_api(name: str, delay: float, counter: dict) -> str:
    """模拟调用一个 API，每次循环都会增加请求计数"""
    print(f"[{name}] 开始请求")
    steps = int(delay * 10)
    for i in range(steps):
        await asyncio.sleep(0.1)
        counter[name] = counter.get(name, 0) + 1
    result = f"{name} 的响应数据"
    print(f"[{name}] 请求完成")
    return result


async def race_requests_wrong():
    """
    ❌ 错误做法：拿到第一个结果后没有取消其他任务
    """
    print("=== 错误做法：不取消输家 ===\n")
    counter = {}

    tasks = {
        asyncio.create_task(call_api("api_a", 1.0, counter), name="api_a"),
        asyncio.create_task(call_api("api_b", 3.0, counter), name="api_b"),
        asyncio.create_task(call_api("api_c", 5.0, counter), name="api_c"),
    }

    # 等待第一个完成
    done, pending = await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)

    winner = done.pop()
    print(f"\n赢家: {winner.get_name()}, 结果: {winner.result()}")
    print(f"还有 {len(pending)} 个任务在后台运行...")

    # ❌ 没有取消 pending 中的任务！
    # 它们会继续运行，继续发请求，继续消耗资源

    # 记录赢家产生时的计数
    count_at_win = dict(counter)

    # 等一会儿，看看输家们是否还在运行
    await asyncio.sleep(3)

    print(f"\n赢家产生时的请求计数: {count_at_win}")
    print(f"3秒后的请求计数: {counter}")
    print("注意 api_b 和 api_c 在赢家产生后仍然在发请求！")

    # 清理：取消所有还在运行的任务
    for task in pending:
        task.cancel()
    await asyncio.gather(*pending, return_exceptions=True)


async def race_requests_correct():
    """
    ✅ 正确做法：手动取消输家（但很容易忘记）
    """
    print("\n\n=== 正确做法：手动取消输家 ===\n")
    counter = {}

    tasks = {
        asyncio.create_task(call_api("api_a", 1.0, counter), name="api_a"),
        asyncio.create_task(call_api("api_b", 3.0, counter), name="api_b"),
        asyncio.create_task(call_api("api_c", 5.0, counter), name="api_c"),
    }

    done, pending = await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)

    winner = done.pop()
    print(f"\n赢家: {winner.get_name()}, 结果: {winner.result()}")

    # ✅ 手动取消所有输家
    for task in pending:
        task.cancel()
        print(f"  手动取消 [{task.get_name()}]")
    await asyncio.gather(*pending, return_exceptions=True)

    count_at_cancel = dict(counter)
    await asyncio.sleep(1)
    print(f"\n取消时的请求计数: {count_at_cancel}")
    print(f"1秒后的请求计数: {counter}")
    print("这次输家被及时取消了，计数不再增长")


async def main():
    await race_requests_wrong()
    await race_requests_correct()

    print("\n\n=== 总结 ===")
    print("Python 的问题:")
    print("  1. asyncio.wait(FIRST_COMPLETED) 不会自动取消输家")
    print("  2. 程序员必须手动遍历 pending 集合并逐个 cancel()")
    print("  3. 忘记取消 = 后台资源泄漏，而且没有任何警告")


asyncio.run(main())
