#include <array>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <functional>
#include <iostream>
#include <unordered_map>
#include <utility>

using namespace std;

const int64_t TARGET_SQUARE = 368'078;

typedef pair<int64_t, int64_t> Position;

const array<Position, 4> DIRECTIONS = { {
    { 0, 1 },
    { -1, 0 },
    { 0, -1 },
    { 1, 0 },
} };

// extend hash function for custom type
namespace std {
template <>
struct hash<Position> {
    size_t operator()(const Position& p) const {
        return hash<int64_t>()(p.first) + hash<int64_t>()(p.second);
    }
};
}

int64_t distance(int64_t target) {
    if (target <= 1) {
        return 0;
    }

    // calculate ring distance, approximately
    int64_t ring = static_cast<int64_t>(ceil(sqrt(target - 1) / 2));

    // calculate offset to middle values
    int64_t side = 2 * ring;
    int64_t maxiumum_value = (side + 1) * (side + 1);
    int64_t offset = (maxiumum_value - target) % side;

    // Hamilton distance
    return ring + abs(offset - ring);
}

int64_t find_spiral_number(int64_t target) {
    // temporary storage
    unordered_map<Position, int64_t> grid;
    grid[{ 0, 0 }] = 1;

    // setup for iteration
    Position cursor = { 0, 0 };
    size_t direction = 0;
    int64_t step = 1;

    // traverse in a spiral
    while (step < target) {
        // find next position
        cursor.first += DIRECTIONS[direction].first;
        cursor.second += DIRECTIONS[direction].second;

        // store neighbor values at position
        int64_t total = 0;
        for (int64_t i = -1; i <= 1; i++) {
            for (int64_t j = -1; j <= 1; j++) {
                if (i == 0 && j == 0) {
                    continue;
                }

                Position neighbor = { cursor.first + i, cursor.second + j };
                unordered_map<Position, int64_t>::iterator value = grid.find(neighbor);
                if (value != grid.end()) {
                    total += value->second;
                }
            }
        }

        // assign value
        grid[cursor] = total;
        if (total > target) {
            return total;
        }

        // check for turn
        Position left_turn = cursor;
        left_turn.first += DIRECTIONS[(direction + 1) % 4].first;
        left_turn.second += DIRECTIONS[(direction + 1) % 4].second;

        if (grid.count(left_turn) == 0) {
            direction = (direction + 1) % 4;
        }

        // next step
        step += 1;
    }

    return INT64_MAX;
}

int main() {
    // answers for both parts
    int64_t first_answer = distance(TARGET_SQUARE);
    int64_t second_answer = find_spiral_number(TARGET_SQUARE);

    cout << "# of steps to carry the data: " << first_answer << endl;
    cout << "first value to exceed target: " << second_answer << endl;

    return 0;
}
