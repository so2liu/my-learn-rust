"""
示例 5: 数据竞争 — 多线程共享可变计数器

运行这段代码多次，你会发现 counter 的最终值经常不是 1000000。
GIL 并不能完全保护你：+= 操作不是原子的（读-改-写三步），
线程切换可能发生在任意两步之间。
"""

import threading

counter = 0


def increment():
    global counter
    for _ in range(500_000):
        counter += 1  # 读-改-写，非原子操作


t1 = threading.Thread(target=increment)
t2 = threading.Thread(target=increment)

t1.start()
t2.start()
t1.join()
t2.join()

# 期望 1000000，实际经常小于这个值
print(f"counter = {counter}")  # 试几次，结果不一样
