"""
示例 21: async task 持有的引用比数据活得久

Python 的 async task 可以自由捕获外部变量。通常 GC 会保活被引用的对象，
但在以下场景中，task 持有的数据可能已经"失效"：
1. numpy array 的 view 指向已释放的底层 buffer
2. mmap 文件被关闭后，映射的内存区域不再有效
3. 变量在循环中被重新赋值，task 看到的是最新值而非创建时的值

本示例演示第 3 种情况：async task 捕获了循环变量，
等到 task 执行时变量已经变了。
"""

import asyncio


async def process(data: dict, task_id: int):
    """模拟异步处理"""
    await asyncio.sleep(0.1)  # 模拟 IO 操作
    print(f"Task {task_id}: 处理数据 = {data}")


async def buggy_main():
    """
    ❌ 有 bug 的版本：所有 task 看到的是同一个 dict 对象，
    而且该对象在循环中被反复修改。
    """
    print("=== 有 bug 的版本 ===")
    configs = [
        {"endpoint": "/users", "timeout": 10},
        {"endpoint": "/orders", "timeout": 20},
        {"endpoint": "/products", "timeout": 30},
    ]

    # 共用一个 dict，循环中反复修改它
    current = {}
    tasks = []
    for i, cfg in enumerate(configs):
        current["endpoint"] = cfg["endpoint"]
        current["timeout"] = cfg["timeout"]
        # task 捕获了 current 的引用，而不是副本
        tasks.append(asyncio.create_task(process(current, i)))

    await asyncio.gather(*tasks)
    # 所有 task 打印的都是最后一个 config 的值！


async def fixed_main():
    """
    ✅ 修复版本：每次创建独立的 dict 副本。
    但 Python 不会强制你这么做。
    """
    print("\n=== 修复版本（显式拷贝）===")
    configs = [
        {"endpoint": "/users", "timeout": 10},
        {"endpoint": "/orders", "timeout": 20},
        {"endpoint": "/products", "timeout": 30},
    ]

    current = {}
    tasks = []
    for i, cfg in enumerate(configs):
        current["endpoint"] = cfg["endpoint"]
        current["timeout"] = cfg["timeout"]
        # 用 .copy() 创建独立副本
        tasks.append(asyncio.create_task(process(current.copy(), i)))

    await asyncio.gather(*tasks)


asyncio.run(buggy_main())
asyncio.run(fixed_main())
