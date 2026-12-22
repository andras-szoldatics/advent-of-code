#include <cstdint>
#include <cstddef>
#include <fstream>
#include <iostream>
#include <queue>
#include <sstream>
#include <string>
#include <unordered_map>
#include <vector>

using namespace std;

typedef unordered_map<int64_t, vector<int64_t>> Graph;
typedef unordered_map<int64_t, size_t> Assigned;
typedef vector<vector<int64_t>> Groups;

struct Village {
    Graph graph;
    Assigned assigned;
    Groups groups;
};

void assign_group(Village& village, int64_t start_id) {
    // check for already assigned node
    if (village.assigned.count(start_id) != 0) {
        return;
    }

    // setup for iteration
    size_t group_id = village.groups.size();
    village.groups.resize(group_id + 1);

    queue<int64_t> queue;
    queue.push(start_id);

    // explore graph
    while (!queue.empty()) {
        int64_t node = queue.front();
        queue.pop();

        if (village.assigned.count(node) == 0) {
            // assign node to group
            village.assigned[node] = group_id;
        } else {
            continue;
        }

        // fill out helper value for groups
        village.groups.at(group_id).push_back(node);

        // add node's connections to queue
        for (int64_t connection : village.graph[node]) {
            if (village.assigned.count(connection) == 0) {
                queue.push(connection);
            }
        }
    }
}

void assign_all_groups(Village& village) {
    for (auto [node, _] : village.graph) {
        if (village.assigned.count(node) == 0) {
            assign_group(village, node);
        }
    }
}

int main() {
    // temporary storage
    Village village;
    string line;

    // read input file
    ifstream input("input.txt");

    // read first & only relevant line
    while (getline(input, line)) {
        stringstream buffer(line);
        string block;

        // get main id
        getline(buffer, block, ' ');
        int64_t main_id = stoll(block);

        // skip next block
        getline(buffer, block, ' ');

        vector<int64_t> connections;
        while (getline(buffer, block, ',')) {
            int64_t id = stoll(block);
            connections.push_back(id);
        }

        // assign connections
        village.graph[main_id] = connections;
    }

    // run the first part on its own
    assign_group(village, 0);
    size_t group_size = village.groups.front().size();
    cout << "group size of the first group: " << group_size << endl;

    // run the second part
    assign_all_groups(village);
    size_t total_groups = village.groups.size();
    cout << "total # of groups: " << total_groups << endl;

    return 0;
}
