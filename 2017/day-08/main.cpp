#include <cstdint>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <unordered_map>

using namespace std;

int main() {
    // temporary storage
    string line;

    // setup for iteration
    unordered_map<string, int64_t> registers;
    int64_t largest_value = INT64_MIN;

    // read input file
    ifstream input("input.txt");
    while (getline(input, line)) {
        // read as blocks
        stringstream buffer(line);
        string block;

        // read first register
        string first;
        getline(buffer, first, ' ');
        if (registers.count(first) == 0) {
            registers[first] = 0;
        }

        // read operator
        getline(buffer, block, ' ');
        bool add = (block == "inc");

        // read value
        getline(buffer, block, ' ');
        int64_t value = stoll(block);

        // read if
        getline(buffer, block, ' ');
        if (block != "if") {
            continue;
        }

        // read second register
        string second;
        getline(buffer, second, ' ');
        if (registers.count(second) == 0) {
            registers[second] = 0;
        }

        // read comparison operator
        string comparison;
        getline(buffer, comparison, ' ');

        // read compared value
        getline(buffer, block, ' ');
        int64_t comparison_value = stoll(block);

        // do the comparison
        int64_t register_value = registers.at(second);
        bool conditional = true;

        if (comparison == "==") {
            conditional = (register_value == comparison_value);
        } else if (comparison == "!=") {
            conditional = (register_value != comparison_value);
        } else if (comparison == "<") {
            conditional = (register_value < comparison_value);
        } else if (comparison == ">") {
            conditional = (register_value > comparison_value);
        } else if (comparison == "<=") {
            conditional = (register_value <= comparison_value);
        } else if (comparison == ">=") {
            conditional = (register_value >= comparison_value);
        }

        // skip operation
        if (!conditional) {
            continue;
        }

        // execute the operation, mark largest value
        if (add) {
            registers[first] += value;

        } else {
            registers[first] -= value;
        }

        if (largest_value < registers[first]) {
            largest_value = registers[first];
        }
    }

    // check for the largest value in final data
    int64_t final_largest = INT64_MIN;
    for (const auto& pair : registers) {
        if (final_largest < pair.second) {
            final_largest = pair.second;
        }
    }

    // first & second part
    cout << "largest value in registers after execution: " << final_largest << endl;
    cout << "largest value in registers during checks: " << largest_value << endl;

    return 0;
}
