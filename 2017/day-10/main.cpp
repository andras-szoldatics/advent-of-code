#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <numeric>
#include <sstream>
#include <string>
#include <utility>
#include <vector>

using namespace std;

const size_t LIST_SIZE = 256;

void twist_list(vector<int64_t>& list, size_t start, size_t length) {
    for (size_t i = 0; i < length / 2; ++i) {
        // calculate wrap-around indices
        size_t first_ix = (start + i) % list.size();
        size_t second_ix = (start + length - 1 - i) % list.size();

        // swap elements
        swap(list[first_ix], list[second_ix]);
    }
}

void do_all_twists(vector<int64_t>& list, const vector<size_t>& twists, size_t repeats = 1) {
    size_t current_pos = 0;
    size_t skip_size = 0;

    while (repeats > 0) {
        for (size_t twist : twists) {
            twist_list(list, current_pos, twist);

            // shift positioning data with wrap-around
            current_pos = (current_pos + twist + skip_size) % list.size();
            skip_size = (skip_size + 1) % list.size();
        }

        // one cycle done
        repeats -= 1;
    }
}

void first_part() {
    // temporary storage
    string block;

    // setup for iteration
    vector<int64_t> list(LIST_SIZE);
    iota(list.begin(), list.end(), 0);

    vector<size_t> twists;

    // read whole input file
    ifstream input("input.txt");
    while (getline(input, block, ',')) {
        int64_t value = stoll(block);
        twists.push_back(value);
    }

    // do the twisting for the first part
    do_all_twists(list, twists);
    int64_t first = list.at(0);
    int64_t second = list.at(1);
    cout << "final product of first two elements: " << first * second << endl;
}

void second_part() {
    // temporary storage
    vector<size_t> twists;
    string input;
    string line;

    // read the whole file into a string
    ifstream file("input.txt");
    while (getline(file, line)) {
        input += line;
    }

    // add the ASCII codes for each character
    for (char c : input) {
        size_t twist = static_cast<size_t>(c);
        twists.push_back(twist);
    }

    // add the ASCII codes for the delimiter
    twists.push_back(17);
    twists.push_back(31);
    twists.push_back(73);
    twists.push_back(47);
    twists.push_back(23);

    // generate the input numbers
    vector<int64_t> list(LIST_SIZE);
    iota(list.begin(), list.end(), 0);

    // do the twisting for the second part
    do_all_twists(list, twists, 64);

    // convert the list to a dense hash
    stringstream buffer;

    for (size_t i = 0; i < LIST_SIZE; i += 16) {
        int64_t value = 0;

        for (size_t j = 0; j < 16; ++j) {
            value ^= list.at(i + j);
        }

        buffer << hex << setw(2) << setfill('0') << value;
    }

    cout << "dense hash of the final round: " << buffer.str() << endl;
}

int main() {
    // do the first & second part
    first_part();
    second_part();

    return 0;
}
