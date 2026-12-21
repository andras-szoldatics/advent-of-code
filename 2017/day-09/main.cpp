#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <string>
#include <unordered_map>

using namespace std;

int main() {
    // temporary storage
    string data_stream;
    string line;

    // setup for iteration
    unordered_map<string, int64_t> registers;

    // read whole input file
    ifstream input("input.txt");
    while (getline(input, line)) {
        data_stream += line;
    }

    // setup for iteration
    bool in_garbage = false;
    int64_t depth = 0;

    int64_t total_score = 0;
    int64_t total_garbage = 0;

    for (size_t ix = 0; ix < data_stream.size(); ix++) {
        // retrieve short-hands
        char c = data_stream.at(ix);

        // check for exclusion flag
        if (c == '!') {
            ix++;
            continue;
        }

        // check for garbage flags
        if (!in_garbage && (c == '<')) {
            in_garbage = true;
            continue;
        } else if (c == '>') {
            in_garbage = false;
            continue;
        }

        if (in_garbage) {
            // count garbage
            total_garbage += 1;
            continue;
        }

        // check for other blocks
        if (c == '{') {
            depth += 1;
            total_score += depth;
        } else if (c == '}') {
            depth -= 1;
        }
    }

    // display results
    cout << "total score of nested blocks: " << total_score << endl;
    cout << "total # of garbage characters: " << total_garbage << endl;

    return 0;
}
