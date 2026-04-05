"""
示例: async 递归 — Python 没有编译期保护

Python 允许你随意编写 async 递归函数，
语法上完全没有障碍，但如果递归过深，
会直接 stack overflow（RecursionError），没有任何编译期提示。

这个例子展示了对树结构的 async 递归遍历。
"""

import asyncio
from dataclasses import dataclass, field


@dataclass
class TreeNode:
    """简单的树节点"""
    value: int
    children: list["TreeNode"] = field(default_factory=list)


async def sum_tree(node: TreeNode) -> int:
    """
    递归遍历树，计算所有节点值的和。

    Python 对 async 递归没有任何特殊要求 —
    你可以像普通函数一样写 await sum_tree(child)。

    但问题是：
    1. 每次递归调用都会在调用栈上分配一个新的 coroutine 帧
    2. Python 默认递归深度限制是 1000
    3. 如果树很深，直接 RecursionError 崩溃
    4. 没有编译期警告，只有运行时才会发现
    """
    total = node.value
    for child in node.children:
        total += await sum_tree(child)  # ← async 递归，语法上毫无障碍
    return total


def build_deep_tree(depth: int) -> TreeNode:
    """构建一棵极深的链式树（退化为链表）"""
    root = TreeNode(value=1)
    current = root
    for i in range(depth):
        child = TreeNode(value=i + 2)
        current.children.append(child)
        current = child
    return root


def build_normal_tree() -> TreeNode:
    """构建一棵正常的小树"""
    return TreeNode(
        value=1,
        children=[
            TreeNode(value=2, children=[
                TreeNode(value=4),
                TreeNode(value=5),
            ]),
            TreeNode(value=3, children=[
                TreeNode(value=6),
            ]),
        ],
    )


async def main():
    # 正常情况：小树没问题
    tree = build_normal_tree()
    result = await sum_tree(tree)
    print(f"正常树的和: {result}")  # 输出: 21

    # 危险情况：深树会 stack overflow
    print("\n尝试遍历深度为 500 的树...")
    deep_tree = build_deep_tree(500)
    result = await sum_tree(deep_tree)
    print(f"深度 500 的树的和: {result}")  # 还行

    print("\n尝试遍历深度为 5000 的树...")
    try:
        deep_tree = build_deep_tree(5000)
        result = await sum_tree(deep_tree)
        print(f"深度 5000 的树的和: {result}")
    except RecursionError:
        # ❌ 运行时才发现！没有任何编译期保护
        print("❌ RecursionError! Python 只有运行时才能发现递归过深")
        print("   而且 async 递归和普通递归一样，没有额外的安全保障")


# Python 的问题总结：
# 1. async 递归写起来毫无障碍（这是优点也是缺点）
# 2. 每个 coroutine 都隐式在堆上分配，但调用栈仍然受限
# 3. 没有编译期提示"你的 Future 类型是递归的、大小无限"
# 4. 唯一的保护是 sys.setrecursionlimit()，但这是全局设置

asyncio.run(main())
