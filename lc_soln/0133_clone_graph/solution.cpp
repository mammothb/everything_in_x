/*
// Definition for a Node.
class Node {
public:
    int val;
    vector<Node*> neighbors;
    Node() {
        val = 0;
        neighbors = vector<Node*>();
    }
    Node(int _val) {
        val = _val;
        neighbors = vector<Node*>();
    }
    Node(int _val, vector<Node*> _neighbors) {
        val = _val;
        neighbors = _neighbors;
    }
};
*/

class Solution {
   public:
    Node* cloneGraph(Node* node) {
        if (node == nullptr) {
            return nullptr;
        }
        std::unordered_map<int, Node*> val_to_node;
        Node* root = new Node(node->val);
        val_to_node[root->val] = root;

        std::stack<std::pair<Node*, Node*>> stack;
        stack.emplace(root, node);
        while (!stack.empty()) {
            auto [copy, orig] = stack.top();
            stack.pop();
            for (Node* new_orig : orig->neighbors) {
                Node* new_copy;
                if (val_to_node.contains(new_orig->val)) {
                    new_copy = val_to_node[new_orig->val];
                } else {
                    new_copy = new Node(new_orig->val);
                    val_to_node[new_copy->val] = new_copy;
                    stack.emplace(new_copy, new_orig);
                }
                copy->neighbors.push_back(new_copy);
            }
        }
        return root;
    }
};

int main() {
    return 0;
}
