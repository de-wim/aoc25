#include <iostream>
#include <vector>
#include <fstream>

using namespace std;

int count_reachable(vector<vector<bool>> &grid, bool remove) {
    int reachable = 0;

    for (int y = 0; y < grid.size(); y++) {
        for (int x = 0; x < grid[y].size(); x++) {
            if (!grid[y][x]) continue;
            int count = 0;
            for (int i = -1; i <= 1; i++) {
                for (int j = -1; j <= 1; j++) {
                    if (x + j < 0 || y + i < 0) continue;
                    if (y + i >= grid.size()) continue;
                    if (x + j >= grid[y].size()) continue;
                    if (i == 0 && j == 0) continue;
                    if (grid[y + i][x + j]) count++;
                }
            }
            if (count < 4) {
                reachable++;
                if (remove) grid[y][x] = false;
            }
        }
    }

    return reachable;
}

int main(int argc, char** argv) {
    ifstream inputFile("examples/4.txt");

    // Check if the file is successfully opened
    if (!inputFile.is_open()) {
        cerr << "Failed to open the file.\n";
        return 1;
    }

    vector<vector<bool>> grid(1, vector<bool>(0, false));
    
    char c;
    while (inputFile.get(c)) {
        switch(c) {
            case '@':
               grid[grid.size() - 1].push_back(true);
               break;
            case '.':
               grid[grid.size() - 1].push_back(false);
               break;
            case '\n':
                grid.push_back(vector<bool>(0, false));
                break;
            default:
               cerr << "unexpected character '" << c << "'\n";
               break;
        }
    }

    bool remove = true;
    int reached = 0;

    do {
        int r = count_reachable(grid, remove);
        reached += r;
        if (r == 0) {
            break;
        }
    } while(remove);
    
    cout << reached << endl;

    return 0;
}