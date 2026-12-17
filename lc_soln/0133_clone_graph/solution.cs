/*
// Definition for a Node.
public class Node {
    public int val;
    public IList<Node> neighbors;

    public Node() {
        val = 0;
        neighbors = new List<Node>();
    }

    public Node(int _val) {
        val = _val;
        neighbors = new List<Node>();
    }

    public Node(int _val, List<Node> _neighbors) {
        val = _val;
        neighbors = _neighbors;
    }
}
*/

public class Solution
{
    public Node CloneGraph(Node node)
    {
        if (node is null)
        {
            return null;
        }
        Node root = new Node(node.val, new List<Node>(node.neighbors.Count));
        Dictionary<int, Node> valToNode = new() { { root.val, root } };

        Stack<Node> stack = [];
        stack.Push(node);
        while (stack.Count > 0)
        {
            Node orig = stack.Pop();
            Node copy = valToNode[orig.val];
            foreach (Node newOrig in orig.neighbors)
            {
                int newVal = newOrig.val;
                if (!valToNode.TryGetValue(newVal, out Node newCopy))
                {
                    newCopy = new Node(newVal, new List<Node>(newOrig.neighbors.Count));
                    valToNode.Add(newVal, newCopy);
                    stack.Push(newOrig);
                }
                copy.neighbors.Add(newCopy);
            }
        }

        return root;
    }
}
