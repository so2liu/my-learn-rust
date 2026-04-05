"""
示例 2: 忘记 await — 协程静默丢失

在 Python 中，如果你忘记写 await，代码不会报错，
只是拿到了一个协程对象而不是结果。
业务逻辑静默失败，数据莫名其妙地丢了。

Python 3.12+ 会发出 RuntimeWarning，但那是运行时警告，
不是编译错误，很容易被忽略。
"""

import asyncio


async def fetch_user(user_id: int) -> dict:
    """模拟一个异步的数据库查询"""
    await asyncio.sleep(0.1)
    return {"id": user_id, "name": "Alice"}


async def process():
    # ❌ 忘记写 await！
    user = fetch_user(1)  # 这里拿到的是 coroutine 对象，不是 dict

    # 下面这行不会报 KeyError，因为 coroutine 对象本身是 truthy 的
    if user:
        print(f"找到用户")  # 会执行！但 user 根本不是字典

    # 如果你尝试访问属性，才会在运行时炸掉
    # print(user["name"])  # TypeError: 'coroutine' object is not subscriptable

    # 而且 Python 会输出一个 RuntimeWarning:
    # "coroutine 'fetch_user' was never awaited"
    # 但这个警告很容易被淹没在日志里


async def main():
    await process()


asyncio.run(main())
