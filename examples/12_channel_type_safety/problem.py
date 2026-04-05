"""
Channel 类型安全问题演示

Python 的 queue.Queue 不做任何类型检查，
你可以往同一个队列里放入 str、int、dict 等任何类型。
消费者要么做 isinstance 检查，要么直接崩溃。
"""

import queue
import threading


def producer(q: queue.Queue):
    """生产者：往队列里放入各种类型的数据"""
    q.put("hello")       # str
    q.put(42)            # int
    q.put({"key": "v"})  # dict
    q.put([1, 2, 3])     # list
    q.put(None)          # 结束信号


def consumer(q: queue.Queue):
    """消费者：假设队列里都是 str，直接调用 .upper()"""
    while True:
        item = q.get()
        if item is None:
            break
        # 危险：我们假设 item 是 str，但实际上可能是任何类型
        try:
            result = item.upper()  # int、dict、list 都没有 .upper() 方法
            print(f"处理结果: {result}")
        except AttributeError as e:
            print(f"运行时错误！item={item!r}, 错误: {e}")


def main():
    q: queue.Queue = queue.Queue()  # 即使加了类型标注，运行时也不会检查

    t_producer = threading.Thread(target=producer, args=(q,))
    t_consumer = threading.Thread(target=consumer, args=(q,))

    t_consumer.start()
    t_producer.start()

    t_producer.join()
    t_consumer.join()


if __name__ == "__main__":
    main()
