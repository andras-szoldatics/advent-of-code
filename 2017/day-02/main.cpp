#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

using namespace std;

int64_t quotient(const vector<int64_t>& numbers) {
    for (size_t first_ix = 0; first_ix < numbers.size(); first_ix++) {
        int64_t first = numbers[first_ix];

        for (size_t second_ix = 0; second_ix < numbers.size(); second_ix++) {
            int64_t second = numbers[second_ix];

            if ((first_ix != second_ix) && (first % second == 0)) {
                return first / second;
            }
        }
    }

    return 0;
}

int main() {
    // temporary storage
    string line;

    // read input file
    ifstream input("input.txt");

    // setup for iteration
    int64_t first_checksum = 0;
    int64_t second_checksum = 0;

    while (getline(input, line)) {
        // temporary storage
        vector<int64_t> numbers;

        // split line into blocks
        stringstream ss(line);
        int64_t number;

        while (ss >> number) {
            numbers.push_back(number);
        }

        if (numbers.empty()) {
            continue;
        }

        // handle checksums for row
        const auto [min_it, max_it] = minmax_element(numbers.begin(), numbers.end());
        first_checksum += *max_it - *min_it;

        second_checksum += quotient(numbers);
    }

    // display result
    cout << "first checksum: " << first_checksum << endl;
    cout << "second checksum: " << second_checksum << endl;

    return 0;
}
