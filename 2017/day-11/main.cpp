#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <string>
#include <unordered_map>

using namespace std;

enum class HexStep : uint8_t {
    None,
    North,
    NorthEast,
    NorthWest,
    South,
    SouthEast,
    SouthWest,
};

HexStep step_from_string(const string& block) {
    if (block == "n") {
        return HexStep::North;
    }
    if (block == "ne") {
        return HexStep::NorthEast;
    }
    if (block == "se") {
        return HexStep::SouthEast;
    }
    if (block == "s") {
        return HexStep::South;
    }
    if (block == "sw") {
        return HexStep::SouthWest;
    }
    if (block == "nw") {
        return HexStep::NorthWest;
    }

    return HexStep::None;
}

const unordered_map<HexStep, array<int64_t, 3>> STEP_MAP = {
    // match as q / r / s coordinates
    { HexStep::None, { 0, 0, 0 } },
    { HexStep::North, { 0, -1, +1 } },
    { HexStep::NorthEast, { +1, -1, 0 } },
    { HexStep::SouthEast, { +1, 0, -1 } },
    { HexStep::South, { 0, +1, -1 } },
    { HexStep::SouthWest, { -1, +1, 0 } },
    { HexStep::NorthWest, { -1, 0, +1 } },
};

class HexPosition {
public:
    // full cubed coordinates
    int64_t q;
    int64_t r;
    int64_t s;

    HexPosition() : q(0), r(0), s(0) {}

    // operator functions
    void operator+=(const HexPosition& rhs) {
        q += rhs.q;
        r += rhs.r;
        s += rhs.s;
    }

    // helper functions
    void move(HexStep step) {
        array<int64_t, 3> delta = STEP_MAP.at(step);
        q += delta[0];
        r += delta[1];
        s += delta[2];
    }

    int64_t distance_from_origin() const {
        // kind-of hamilton distance
        return (abs(q) + abs(r) + abs(s)) / 2;
    }
};

int main() {
    // temporary storage
    HexPosition cursor;
    string block;

    // read input file
    ifstream input("input.txt");
    int64_t longest_distance = 0;

    // read first & only relevant line
    while (getline(input, block, ',')) {
        HexStep step = step_from_string(block);
        cursor.move(step);

        int64_t distance = cursor.distance_from_origin();
        longest_distance = max(longest_distance, distance);
    }

    // first part of the sarch
    cout << "# of steps to reach: " << cursor.distance_from_origin() << endl;
    cout << "# of steps at farthest: " << longest_distance << endl;

    return 0;
}
