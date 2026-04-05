"""
问题演示：忘记释放锁导致死锁

在 Python 中，如果使用 acquire/release 模式而不是 with 语句，
一旦在 acquire() 和 release() 之间发生异常，锁就永远不会被释放，
导致其他线程永远阻塞（死锁）。
"""

import os
import sys
import threading
import time

# 共享资源
counter = 0
lock = threading.Lock()


def unsafe_increment(name: str):
    """
    不安全的递增操作：手动 acquire/release，
    如果中间发生异常，锁永远不会被释放。
    """
    global counter
    print(f"[{name}] 尝试获取锁...")
    lock.acquire()
    print(f"[{name}] 已获取锁")

    # 模拟：在持有锁期间发生异常
    if name == "线程A":
        print(f"[{name}] 处理中发生异常！锁未释放！")
        raise RuntimeError("意外错误")

    # 这行代码永远不会执行（对线程A来说）
    counter += 1
    print(f"[{name}] counter = {counter}")
    lock.release()  # 线程A永远不会执行到这里
    print(f"[{name}] 已释放锁")


def main():
    print("=== 演示：忘记释放锁导致死锁 ===\n")

    # 线程A 获取锁后抛出异常，锁不会被释放
    t1 = threading.Thread(target=unsafe_increment, args=("线程A",))
    # 线程B 将永远等待锁（设为 daemon，避免进程无法退出）
    t2 = threading.Thread(target=unsafe_increment, args=("线程B",), daemon=True)

    t1.start()
    time.sleep(0.5)  # 确保线程A先执行
    t2.start()

    t1.join(timeout=1)  # 线程A因异常结束
    t2.join(timeout=3)  # 线程B超时，因为锁永远不会被释放

    if t2.is_alive():
        print("\n❌ 线程B 仍在等待锁... 死锁发生了！")
        print("   原因：线程A 异常退出时没有释放锁")
        print("   线程B 将永远阻塞在 lock.acquire()")

    print("\n--- 正确做法：使用 with 语句 ---")
    print("   with lock:")
    print("       # 即使异常，锁也会自动释放")
    print("   但问题是：Python 不会强制你使用 with 语句！")

    # 强制退出，因为 daemon 线程仍在阻塞
    sys.stdout.flush()
    sys.stderr.flush()
    os._exit(0)


if __name__ == "__main__":
    main()
