#include <algorithm>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <string>
#include <sstream>
#include <unordered_set>

using namespace std;

int main() {
    // temporary storage
    string line;

    // read input file
    ifstream input("input.txt");
    int64_t exact_count = 0;
    int64_t sorted_count = 0;

    while (getline(input, line)) {
        // setup for iteration
        unordered_set<string> exact_match;
        bool exact_valid = true;

        unordered_set<string> sorted_match;
        bool sorted_valid = true;

        // parse blocks
        stringstream ss(line);
        string block;

        while (getline(ss, block, ' ')) {
            // check for exact match
            if (exact_match.count(block) == 0) {
                exact_match.insert(block);
            } else {
                exact_valid = false;
            }

            // check for sorted match
            string sorted_block = block;
            sort(sorted_block.begin(), sorted_block.end());

            if (sorted_match.count(sorted_block) == 0) {
                sorted_match.insert(sorted_block);
            } else {
                sorted_valid = false;
            }

            // check for termination
            if (!exact_valid && !sorted_valid) {
                break;
            }
        }

        if (exact_valid) {
            exact_count += 1;
        }

        if (sorted_valid) {
            sorted_count += 1;
        }
    }

    // answers for both parts
    cout << "# of valid phrases (exact): " << exact_count << endl;
    cout << "# of valid phrases (sorted): " << sorted_count << endl;

    return 0;
}
