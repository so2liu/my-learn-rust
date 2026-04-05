"""
问题演示：Condvar 虚假唤醒

Python 的 Condition.wait() 可能会发生虚假唤醒（spurious wakeup），
即没有任何线程调用 notify()，wait() 也可能返回。
如果开发者忘记在循环中检查条件，就会导致逻辑错误。
"""

import threading
import time

# 共享状态
data_ready = False
shared_data = None
condition = threading.Condition()


def consumer_buggy():
    """
    有 bug 的消费者：只调用一次 wait()，不检查条件。
    如果发生虚假唤醒，会在数据未准备好时就继续执行。
    """
    global shared_data
    with condition:
        print("[消费者-有bug] 等待数据...")
        condition.wait()  # ❌ 只等待一次，不检查条件！
        # 虚假唤醒后，data_ready 可能仍然是 False
        print(f"[消费者-有bug] 醒来了！data_ready={data_ready}, data={shared_data}")
        if not data_ready:
            print("[消费者-有bug] ❌ 虚假唤醒！数据还没准备好但已经继续执行了！")


def consumer_correct():
    """
    正确的消费者：在循环中检查条件。
    但这个模式需要开发者主动记住，Python 不会强制你这样做。
    """
    global shared_data
    with condition:
        print("[消费者-正确] 等待数据...")
        # ✓ 正确做法：在循环中检查条件
        while not data_ready:
            condition.wait()
        print(f"[消费者-正确] 数据已准备好: {shared_data}")


def consumer_with_predicate():
    """
    使用 wait_for() 的消费者（Python 3.2+）。
    虽然更安全，但开发者需要知道这个 API 的存在。
    """
    global shared_data
    with condition:
        print("[消费者-wait_for] 等待数据...")
        condition.wait_for(lambda: data_ready)
        print(f"[消费者-wait_for] 数据已准备好: {shared_data}")


def producer():
    """生产者：准备数据并通知消费者"""
    global data_ready, shared_data
    time.sleep(0.5)
    with condition:
        shared_data = "重要数据"
        data_ready = True
        print("[生产者] 数据已准备好，通知所有消费者")
        condition.notify_all()


def main():
    print("=== 演示：Condvar 虚假唤醒问题 ===\n")

    print("--- 常见错误模式 ---")
    print("condition.wait()  # 只等待一次，不检查条件")
    print("# 虚假唤醒后可能在条件不满足时继续执行\n")

    print("--- 正确模式（需要开发者主动使用） ---")
    print("while not condition_met:")
    print("    condition.wait()")
    print("")
    print("# 或者使用 wait_for（Python 3.2+）：")
    print("condition.wait_for(lambda: condition_met)\n")

    # 演示有 bug 的消费者：手动 notify 模拟虚假唤醒
    print("--- 演示：有 bug 的消费者（模拟虚假唤醒） ---")
    data_ready = False
    shared_data = None

    def spurious_notifier():
        """模拟虚假唤醒：在数据未准备好时就 notify"""
        time.sleep(0.2)
        with condition:
            print("[模拟虚假唤醒] notify，但数据还没准备好！")
            condition.notify_all()

    buggy_thread = threading.Thread(target=consumer_buggy)
    spurious_thread = threading.Thread(target=spurious_notifier)
    buggy_thread.start()
    spurious_thread.start()
    buggy_thread.join()
    spurious_thread.join()

    # 演示正确用法
    print("\n--- 演示：正确的消费者 ---")
    data_ready = False
    shared_data = None

    threads = [
        threading.Thread(target=consumer_correct),
        threading.Thread(target=consumer_with_predicate),
        threading.Thread(target=producer),
    ]

    for t in threads:
        t.start()
    for t in threads:
        t.join()

    print("\n❌ Python 的问题：")
    print("   - condition.wait() 是最直觉的 API，但容易写出 bug")
    print("   - 编译器/解释器不会警告你忘记检查条件")
    print("   - 需要开发者了解虚假唤醒的概念并主动防范")


if __name__ == "__main__":
    main()
