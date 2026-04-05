"""
示例 20: spawn 的闭包引用了栈上变量 — 循环变量捕获陷阱

Python 的线程可以自由引用外部局部变量，但在循环中启动线程时，
所有线程共享同一个循环变量。等线程真正执行时，循环早已结束，
变量已经变成最后一个值。

运行这段代码，你会看到大部分线程打印的都是最后一个 URL，
而不是各自"预期"的 URL。
"""

import threading
import time

urls = [
    "https://api.example.com/users",
    "https://api.example.com/orders",
    "https://api.example.com/products",
    "https://api.example.com/inventory",
    "https://api.example.com/reports",
]


def fetch(url: str, index: int):
    """模拟网络请求"""
    time.sleep(0.1)  # 模拟延迟
    print(f"线程 {index}: 正在请求 {url}")


# ❌ 经典 bug：循环变量捕获
# 所有线程共享同一个变量 url，等线程开始执行时，
# url 已经变成循环的最后一个值
threads = []
for i, url in enumerate(urls):
    # url 是循环变量，线程启动后才读取它
    # 但此时循环可能已经走到下一轮甚至结束了
    t = threading.Thread(target=lambda: fetch(url, i))
    threads.append(t)

for t in threads:
    t.start()

for t in threads:
    t.join()

print("\n--- 注意：大部分线程打印的是最后一个 URL ---")
print("--- 因为 lambda 捕获的是变量引用，不是值的拷贝 ---")

# ✅ Python 的修复方式：用默认参数强制拷贝
print("\n=== 修复版本（默认参数绑定）===")
threads2 = []
for i, url in enumerate(urls):
    # 用默认参数 url=url 在定义时绑定当前值
    t = threading.Thread(target=lambda url=url, i=i: fetch(url, i))
    threads2.append(t)

for t in threads2:
    t.start()

for t in threads2:
    t.join()
