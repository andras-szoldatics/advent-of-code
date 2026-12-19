#include <cstdint>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>

using namespace std;

int64_t check_program_1(const vector<int64_t>& instructions) {
    // temporary storage
    vector<int64_t> state = instructions;

    // setup for iteration
    int64_t limit = static_cast<int64_t>(instructions.size());
    int64_t steps = 0;
    int64_t cursor = 0;

    while (cursor < limit && cursor >= 0) {
        int64_t& offset = state[cursor];
        cursor += offset;

        // increment offset after use
        offset += 1;
        steps += 1;
    }

    return steps;
}

int64_t check_program_2(const vector<int64_t>& instructions) {
    // temporary storage
    vector<int64_t> state = instructions;

    // setup for iteration
    int64_t limit = static_cast<int64_t>(instructions.size());
    int64_t steps = 0;
    int64_t cursor = 0;

    while (cursor < limit && cursor >= 0) {
        int64_t& offset = state[cursor];
        cursor += offset;

        // increment offset after use
        if (offset >= 3) {
            offset -= 1;
        } else {
            offset += 1;
        }
        steps += 1;
    }

    return steps;
}

int main() {
    // temporary storage
    string line;

    // read input file
    ifstream input("input.txt");
    vector<int64_t> instructions;

    while (getline(input, line)) {
        int64_t value = stoll(line);
        instructions.push_back(value);
    }

    // check program
    int64_t first_steps = check_program_1(instructions);
    cout << "# of steps to jump outside: " << first_steps << endl;

    int64_t second_steps = check_program_2(instructions);
    cout << "# of steps to strangely jump outside: " << second_steps << endl;

    return 0;
}
