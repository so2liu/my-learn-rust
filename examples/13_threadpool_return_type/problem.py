"""
线程池返回值类型问题演示

Python 的 concurrent.futures.ThreadPoolExecutor.submit() 返回 Future[Any]。
调用 .result() 得到的是 Any，没有类型保证。
不同任务可能返回完全不同的类型，但 Python 不会阻止你混用。
"""

from concurrent.futures import ThreadPoolExecutor, Future


def fetch_user_name(user_id: int) -> str:
    """返回用户名（str）"""
    return f"用户_{user_id}"


def fetch_user_age(user_id: int) -> int:
    """返回用户年龄（int）"""
    return 25 + user_id


def fetch_user_profile(user_id: int) -> dict:
    """返回用户资料（dict）"""
    return {"id": user_id, "name": f"用户_{user_id}", "age": 25 + user_id}


def main():
    with ThreadPoolExecutor(max_workers=3) as pool:
        # 三个任务返回完全不同的类型
        future_name: Future = pool.submit(fetch_user_name, 1)
        future_age: Future = pool.submit(fetch_user_age, 1)
        future_profile: Future = pool.submit(fetch_user_profile, 1)

        # .result() 返回 Any，没有类型保证
        name = future_name.result()
        age = future_age.result()
        profile = future_profile.result()

        # 危险：混淆了返回值的用途
        # 假设开发者不小心搞混了变量
        print(f"用户名: {name}")
        print(f"年龄: {age}")

        # 错误：把 age（int）当成 str 来拼接
        try:
            greeting = "你好, " + age  # TypeError: can only concatenate str to str
            print(greeting)
        except TypeError as e:
            print(f"运行时错误！{e}")

        # 错误：把 name（str）当成 dict 来取键
        try:
            user_id = name["id"]  # TypeError: string indices must be integers
            print(f"用户ID: {user_id}")
        except TypeError as e:
            print(f"运行时错误！{e}")

        # 更隐蔽的情况：把不同任务的 Future 放进同一个列表
        futures = [future_name, future_age, future_profile]
        for f in futures:
            result = f.result()  # 每次返回的类型都不一样，但代码不报错
            print(f"结果类型: {type(result).__name__}, 值: {result}")


if __name__ == "__main__":
    main()
