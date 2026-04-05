"""
问题演示：Channel 关闭通知缺失

Python 的 queue.Queue 没有"所有生产者已完成"的内置信号机制。
消费者调用 .get() 会永远阻塞，即使所有生产者都已经退出。
常见的 workaround 是发送哨兵值（sentinel）或使用 timeout，但都不够优雅。
"""

import queue
import threading
import time


def producer(q: queue.Queue, producer_id: int, items: list[str]):
    """生产者：往队列中放入数据"""
    for item in items:
        time.sleep(0.1)
        q.put(f"[生产者{producer_id}] {item}")
        print(f"[生产者{producer_id}] 发送: {item}")
    print(f"[生产者{producer_id}] 完成，退出")


def consumer_buggy(q: queue.Queue):
    """
    有 bug 的消费者：永远等待新数据。
    当所有生产者退出后，消费者会永远阻塞在 get() 上。
    """
    print("[消费者] 开始接收数据...")
    while True:
        item = q.get()  # ❌ 如果队列为空且没有生产者了，永远阻塞！
        print(f"[消费者] 收到: {item}")


def consumer_with_timeout(q: queue.Queue):
    """
    使用 timeout 的 workaround：不优雅，而且超时时间难以选择。
    太短会导致误判，太长会导致延迟。
    """
    print("[消费者] 开始接收数据（使用超时）...")
    while True:
        try:
            item = q.get(timeout=1.0)  # 1秒超时
            print(f"[消费者] 收到: {item}")
        except queue.Empty:
            print("[消费者] 超时，假设生产者已完成（但不确定！）")
            break


def consumer_with_sentinel(q: queue.Queue, num_producers: int):
    """
    使用哨兵值的 workaround：需要知道生产者数量，容易出错。
    """
    print("[消费者] 开始接收数据（使用哨兵值）...")
    finished_count = 0
    while finished_count < num_producers:
        item = q.get()
        if item is None:  # None 作为哨兵值
            finished_count += 1
            print(f"[消费者] 一个生产者完成（{finished_count}/{num_producers}）")
        else:
            print(f"[消费者] 收到: {item}")
    print("[消费者] 所有生产者已完成")


def main():
    print("=== 演示：Channel 关闭通知缺失 ===\n")

    # --- 演示1：消费者永远阻塞（使用超时避免卡死） ---
    print("--- 演示1：消费者使用超时来避免永远阻塞 ---")
    q: queue.Queue[str] = queue.Queue()

    producers = [
        threading.Thread(target=producer, args=(q, 1, ["数据A", "数据B"])),
        threading.Thread(target=producer, args=(q, 2, ["数据C"])),
    ]
    consumer_thread = threading.Thread(target=consumer_with_timeout, args=(q,))

    for p in producers:
        p.start()
    consumer_thread.start()

    for p in producers:
        p.join()
    consumer_thread.join()

    # --- 演示2：使用哨兵值 ---
    print("\n--- 演示2：使用哨兵值（需要手动管理） ---")
    q2: queue.Queue[str | None] = queue.Queue()
    num_producers = 2

    def producer_with_sentinel(q: queue.Queue, producer_id: int, items: list[str]):
        for item in items:
            time.sleep(0.1)
            q.put(f"[生产者{producer_id}] {item}")
        q.put(None)  # 手动发送哨兵值

    producers2 = [
        threading.Thread(
            target=producer_with_sentinel, args=(q2, 1, ["数据X", "数据Y"])
        ),
        threading.Thread(target=producer_with_sentinel, args=(q2, 2, ["数据Z"])),
    ]
    consumer_thread2 = threading.Thread(
        target=consumer_with_sentinel, args=(q2, num_producers)
    )

    for p in producers2:
        p.start()
    consumer_thread2.start()

    for p in producers2:
        p.join()
    consumer_thread2.join()

    print("\n❌ Python 的问题：")
    print("   - queue.Queue 没有'channel 已关闭'的概念")
    print("   - 消费者不知道生产者是否已全部退出")
    print("   - 只能用 timeout 或哨兵值等 workaround")
    print("   - 哨兵值需要知道生产者数量，容易出错")
    print("   - timeout 时间难以选择，不可靠")


if __name__ == "__main__":
    main()
