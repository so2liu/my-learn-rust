"""
全局可变状态问题演示

Python 中全局变量可以在任何地方通过 global 关键字修改。
没有保护机制，没有警告。任何函数都可以偷偷改掉全局状态。

注意：CPython 的 GIL 会让简单的 counter += 1 竞争不易复现，
但全局状态被任意修改的问题是真实存在的。
"""

import threading

# 全局可变状态——任何函数都可以修改
counter = 0
config = {"debug": False, "max_retries": 3}


def increment_counter():
    """直接修改全局变量——没有任何保护"""
    global counter
    for _ in range(100_000):
        counter += 1  # 非原子操作：读取 -> 加1 -> 写回


def sneaky_mutation():
    """任何函数都可以悄悄修改全局状态，没有警告"""
    global counter
    counter = -999  # 直接覆盖，其他线程的累加全白费了


def modify_config():
    """修改全局 config——不需要任何权限声明"""
    # dict 是可变对象，甚至不需要 global 关键字就能修改内容
    config["debug"] = True
    config["max_retries"] = 0
    config["new_key"] = "意外的新字段"


def business_logic():
    """依赖 config 的业务逻辑——完全不知道 config 已被篡改"""
    for i in range(config["max_retries"]):
        print(f"  重试第 {i+1} 次...")
    if config["max_retries"] == 0:
        print("  max_retries 被改成了 0，重试逻辑完全失效！")


def main():
    # 问题1：全局变量被任意修改，没有访问控制
    print("=== 问题1：任何函数都能修改全局状态 ===")
    print(f"初始 config: {config}")
    modify_config()  # 偷偷修改了 config
    print(f"被修改后的 config: {config}")
    business_logic()  # 业务逻辑被破坏了

    # 问题2：全局变量可以被任意覆盖
    print("\n=== 问题2：全局变量可以被直接覆盖 ===")
    print(f"初始 counter: {counter}")

    threads = []
    for _ in range(4):
        t = threading.Thread(target=increment_counter)
        threads.append(t)
        t.start()

    for t in threads:
        t.join()

    print(f"累加后 counter: {counter}")

    # 一个函数就能把所有工作清零
    sneaky_mutation()
    print(f"被偷偷覆盖后的 counter: {counter}")
    print("没有任何警告或错误！")

    # 问题3：dict 甚至不需要 global 关键字就能被修改
    print("\n=== 问题3：可变对象不需要 global 就能修改 ===")
    print("dict、list 等可变对象，任何函数拿到引用就能改内容")
    print("Python 完全没有 '只读引用' 的概念")


if __name__ == "__main__":
    main()
