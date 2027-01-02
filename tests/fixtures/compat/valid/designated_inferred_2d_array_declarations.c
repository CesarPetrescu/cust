typedef int Row[2];

Row global_values[] = {[1] = {3, 4}, {5, 6}};
int direct_global[][2] = {[2] = {9, 10}, [0] = {1, 2}};

int main(void) {
    static Row local_values[] = {[1] = {7, 8}};
    int marker = 0;
    Row values[] = {[1] = {marker = marker + 1, 4}, {5, 6}};
    int direct[][2] = {[1] = {[0] = 7, 8}, {9, 10}};
    Row fixed[3] = {[2] = {11, 12}, [0] = {13, 14}};

    if (marker != 1) return 1;
    if (sizeof(values) != 3 * sizeof(Row)) return 2;
    if (sizeof(values[0]) != sizeof(Row)) return 3;
    if (sizeof(global_values) != 3 * sizeof(Row)) return 4;
    if (sizeof(direct_global) != 3 * sizeof(int) * 2) return 5;
    if (marker != 1) return 13;
    if (global_values[0][0] != 0 || global_values[0][1] != 0) return 6;
    if (global_values[1][0] != 3 || global_values[2][1] != 6) return 7;
    if (direct_global[0][0] != 1 || direct_global[1][0] != 0
        || direct_global[2][1] != 10) return 8;
    if (local_values[0][0] != 0 || local_values[1][1] != 8) return 9;
    if (values[0][0] != 0 || values[1][0] != 1 || values[1][1] != 4
        || values[2][0] != 5 || values[2][1] != 6) return 10;
    if (direct[0][0] != 0 || direct[1][0] != 7 || direct[1][1] != 8
        || direct[2][0] != 9 || direct[2][1] != 10) return 11;
    if (fixed[0][0] != 13 || fixed[0][1] != 14 || fixed[1][0] != 0
        || fixed[2][0] != 11 || fixed[2][1] != 12) return 12;
    return 0;
}
