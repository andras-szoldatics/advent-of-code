#include <algorithm>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <optional>
#include <queue>
#include <sstream>
#include <string>
#include <unordered_map>
#include <utility>
#include <vector>

using namespace std;

class Program {
public:
    // original values
    string name;
    int64_t weight;
    vector<string> children;

    // generated values
    optional<string> parent;
    optional<int64_t> total_weight;

    Program(const string& line) {
        // temporary storage
        stringstream buffer(line);
        string block;

        // abcde (28) -> x, yz,  zs
        getline(buffer, block, ' ');
        name = block;

        // strip parentheses for weight
        getline(buffer, block, ' ');
        weight = stoll(block.substr(1, block.size() - 2));

        // check for arrow, as children are optional
        getline(buffer, block, ' ');
        if (block == "->") {
            while (getline(buffer, block, ' ')) {
                if (!block.empty()) {
                    if (block.back() == ',') {
                        block.pop_back();
                    }

                    children.push_back(block);
                }
            }
        }
    }
};

void fill_out_parents(unordered_map<string, Program>& programs) {
    // fill out parentage
    for (auto& [name, program] : programs) {
        for (const auto& child : program.children) {
            if (programs.count(child)) {
                programs.at(child).parent = name;
            }
        }
    }
}

string find_root_program(const unordered_map<string, Program>& programs) {
    // return the only program without parents
    for (const auto& [name, program] : programs) {
        if (!program.parent) {
            return name;
        }
    }

    return {};
}

void fill_out_weights(unordered_map<string, Program>& programs) {
    // setup for iteration
    queue<string> queue;

    // nodes with no children has their weight already given
    for (auto& [name, program] : programs) {
        if (program.children.empty()) {
            program.total_weight = program.weight;

            if (program.parent) {
                queue.push(program.parent.value());
            }
        }
    }

    // iterate through queue to calculate total weights
    while (!queue.empty()) {
        string name = queue.front();
        queue.pop();

        // retrieve short-hands
        Program& program = programs.at(name);

        // check for already calculated weight
        if (program.total_weight) {
            continue;
        } else {
            program.total_weight = program.weight;
        }

        // calculate the weight, once
        for (const string& child : program.children) {
            Program& child_program = programs.at(child);

            if (program.total_weight && child_program.total_weight) {
                program.total_weight.value() += child_program.total_weight.value();
            }

            if (program.parent) {
                // extend towards the parents
                queue.push(program.parent.value());
            }
        }
    }
}

pair<string, int64_t> find_unbalanced_program(const unordered_map<string, Program>& programs, const string& root_program) {
    // setup for iteration
    string cursor = root_program;
    int64_t expected = 0;

    while (!cursor.empty()) {
        // retrieve short-hands
        const Program& program = programs.at(cursor);

        // check for children unbalance
        vector<int64_t> child_weights;
        for (const string& child : program.children) {
            const Program& child_program = programs.at(child);
            child_weights.push_back(child_program.total_weight.value_or(0));
        }

        // median should be the expected value
        sort(child_weights.begin(), child_weights.end());
        int64_t median = child_weights.size() > 0 ? child_weights.at(child_weights.size() / 2) : 0;

        if ((child_weights.front() == median) && (child_weights.back() == median)) {
            // compare the last expected to current total
            int64_t delta = expected - program.total_weight.value_or(0);
            return { cursor, program.weight + delta };
        } else {
            // find the child program that is unbalanced
            for (const string& child : program.children) {
                const Program& child_program = programs.at(child);
                if (child_program.total_weight.value_or(0) != median) {
                    expected = median;
                    cursor = child;
                    break;
                }
            }
        }
    }

    return { cursor, 0 };
}

int main() {
    // temporary storage
    unordered_map<string, Program> programs;
    string line;

    // read input file
    ifstream input("input.txt");

    while (getline(input, line)) {
        Program program(line);

        if (!program.name.empty()) {
            programs.emplace(program.name, program);
        }
    }

    // find the program with not parents, should be only one
    fill_out_parents(programs);
    string root_program = find_root_program(programs);
    cout << "program that has no parents: " << root_program << endl;

    // calculate total weights across links
    fill_out_weights(programs);
    auto [unbalanced_program, weight] = find_unbalanced_program(programs, root_program);
    cout << "unbalanced program: " << unbalanced_program << ", weight should be: " << weight << endl;

    return 0;
}
