"""
并发迭代时修改集合问题演示

Python 中：
- 迭代 dict 时修改会抛出 RuntimeError
- 迭代 list 时修改会静默产生错误结果（更危险！）
"""


def dict_iteration_mutation():
    """迭代 dict 时修改——RuntimeError"""
    print("=== dict 迭代时修改 ===")
    users = {1: "Alice", 2: "Bob", 3: "Charlie"}

    try:
        for user_id, name in users.items():
            if name == "Bob":
                # 在迭代过程中删除元素
                del users[user_id]  # RuntimeError!
    except RuntimeError as e:
        print(f"运行时错误: {e}")


def list_iteration_mutation_silent_bug():
    """迭代 list 时修改——静默错误（更危险！）"""
    print("\n=== list 迭代时修改（静默 bug）===")
    numbers = [2, 4, 6, 1, 3, 8, 5, 10, 7, 9]

    # 想要删除所有偶数
    print(f"原始列表: {numbers}")
    for n in numbers:
        if n % 2 == 0:
            numbers.remove(n)  # 删除后后面的元素前移，迭代器跳过下一个

    # 结果不正确！有些偶数没被删掉
    print(f"期望结果: [1, 3, 5, 7, 9]")
    print(f"实际结果: {numbers}")
    if any(n % 2 == 0 for n in numbers):
        print(f"错误！部分偶数残留了")


def list_remove_during_iteration():
    """另一种常见的错误模式"""
    print("\n=== list.remove() 在迭代中 ===")
    items = ["a", "b", "b", "c", "b", "d"]

    print(f"原始列表: {items}")
    print(f"想要删除所有 'b'")

    for item in items:
        if item == "b":
            items.remove(item)  # 修改列表，跳过下一个元素

    print(f"期望结果: ['a', 'c', 'd']")
    print(f"实际结果: {items}")
    print(f"错误！有 'b' 残留了")


def set_iteration_mutation():
    """迭代 set 时修改——RuntimeError"""
    print("\n=== set 迭代时修改 ===")
    s = {1, 2, 3, 4, 5}

    try:
        for item in s:
            if item == 3:
                s.add(100)  # RuntimeError!
    except RuntimeError as e:
        print(f"运行时错误: {e}")


def main():
    dict_iteration_mutation()
    list_iteration_mutation_silent_bug()
    list_remove_during_iteration()
    set_iteration_mutation()

    print("\n总结：")
    print("- dict/set 迭代时修改：RuntimeError（至少能发现）")
    print("- list 迭代时修改：静默产生错误结果（最危险！）")


if __name__ == "__main__":
    main()
