"""
示例 6: 跨线程发送非线程安全对象

Python 的 threading 没有任何机制阻止你把非线程安全的对象
传到另一个线程。运行时可能偶尔正常，偶尔崩溃，非常难调试。

这个例子展示：在子线程中操作主线程创建的 socket 连接，
这是一个经典的"线程安全"坑。
"""

import socket
import threading


def handler(conn: socket.socket):
    """在子线程里操作主线程的 socket"""
    try:
        # 多个线程同时读写同一个 socket，行为未定义
        conn.sendall(b"hello from thread")
        data = conn.recv(1024)
        print(f"收到: {data}")
    except Exception as e:
        print(f"出错了: {e}")


def main():
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    # 假设连接了某个服务...
    # sock.connect(("example.com", 80))

    # ❌ 把同一个 socket 传给多个线程，Python 不会阻止你
    threads = []
    for _ in range(5):
        t = threading.Thread(target=handler, args=(sock,))
        threads.append(t)
        t.start()

    for t in threads:
        t.join()

    sock.close()


# 更隐蔽的例子：把 sqlite3.Connection 传到子线程
# sqlite3 默认不允许跨线程使用（check_same_thread=True），
# 但很多人会设置 check_same_thread=False 来"解决"这个错误，
# 然后在生产环境遇到数据损坏。
import sqlite3


def bad_sqlite_example():
    conn = sqlite3.connect(":memory:", check_same_thread=False)  # ❌ 危险！
    conn.execute("CREATE TABLE users (id INTEGER, name TEXT)")

    def insert(name):
        # 多线程并发写同一个 SQLite 连接 → 数据损坏
        conn.execute("INSERT INTO users VALUES (1, ?)", (name,))
        conn.commit()

    threads = [threading.Thread(target=insert, args=(f"user_{i}",)) for i in range(10)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()


if __name__ == "__main__":
    # main()
    bad_sqlite_example()
