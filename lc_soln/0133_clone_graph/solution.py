"""
# Definition for a Node.
class Node:
    def __init__(self, val: int = 0, neighbors: Optional[List['Node']] = None):
        self.val = val
        self.neighbors = neighbors if neighbors is not None else []
"""


class Solution:
    def cloneGraph(self, node: Optional["Node"]) -> Optional["Node"]:
        if node is None:
            return None
        root = Node(node.val)
        val_to_copy = {root.val: root}
        stack = [(root, node)]
        while stack:
            copy, orig = stack.pop()
            for new_orig in orig.neighbors:
                if new_orig.val in val_to_copy:
                    new_copy = val_to_copy[new_orig.val]
                else:
                    new_copy = Node(new_orig.val)
                    val_to_copy[new_copy.val] = new_copy
                    stack.append((new_copy, new_orig))
                copy.neighbors.append(new_copy)
        return root


def main(): ...


if __name__ == "__main__":
    main()
