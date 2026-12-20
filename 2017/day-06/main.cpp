#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <string>
#include <unordered_map>
#include <utility>
#include <vector>

using namespace std;

struct Result {
    int64_t steps_to_repeat;
    int64_t cycle_size;
};

string as_string_key(const vector<int64_t>& numbers) {
    // handle obvious edge case
    if (numbers.empty()) {
        return {};
    }

    // assemble string
    string result = to_string(numbers.front());

    for (size_t i = 1; i < numbers.size(); ++i) {
        result += "_" + to_string(numbers[i]);
    }

    return result;
}

Result reallocate_blocks(const vector<int64_t>& numbers) {
    // handle obvious edge case
    if (numbers.empty()) {
        return { 0, 0 };
    }

    // temporary storage
    unordered_map<string, int64_t> matched;
    vector<int64_t> state = numbers;

    // setup for iteration
    int64_t steps = 0;
    string key = as_string_key(state);
    pair<unordered_map<string, int64_t>::iterator, bool> entry =
        matched.emplace(key, steps);

    while (entry.second) {
        // find largest block
        auto target_it = max_element(state.begin(), state.end());
        int64_t value = *target_it;
        *target_it = 0;

        // distribute value
        while (value > 0) {
            // shift to next index, with wrap-around
            if (++target_it == state.end()) {
                target_it = state.begin();
            }

            // drop one value
            *target_it += 1;
            value -= 1;
        }

        // generate new state
        steps += 1;
        key = as_string_key(state);

        entry = matched.emplace(key, steps);
    }

    return Result{ steps, steps - entry.first->second };
}

int main() {
    // temporary storage
    string line;

    // read input file
    ifstream input("input.txt");

    // split line into blocks
    vector<int64_t> numbers;
    int64_t number;

    while (input >> number) {
        numbers.push_back(number);
    }

    // first part
    Result result = reallocate_blocks(numbers);
    cout << "# of steps for first repeated state: " << result.steps_to_repeat << endl;
    cout << "cycle size of the infinite loop: " << result.cycle_size << endl;

    return 0;
}
