int global_values[][2] = {{1, 2}, {3, 4}};

int main(void) {
    static int local_values[][2] = {{5, 6}};
    char letters[][2] = {{'A', 'B'}};
    _Bool flags[][2] = {{1, 0}, {2, 3}};
    double reals[][2] = {{1.5, 2.5}};
    int marker = 0;
    int values[][2] = {{marker = marker + 1, 2}, {3, 4}}, fixed[1][1] = {{5}};
    int size = sizeof(values);
    int row_size = sizeof(values[0]);

    if (global_values[1][1] != 4 || local_values[0][1] != 6) return 1;
    if (letters[0][1] != 'B' || flags[1][1] != 1 || reals[0][1] != 2.5) return 2;
    if (marker != 1 || size != 4 * sizeof(int) || row_size != 2 * sizeof(int)) return 3;
    if (values[1][0] != 3 || fixed[0][0] != 5) return 4;

    int sum = 0;
    int seen = 0;
    for (int loop_values[][2] = {{7, 8}, {9, 10}}; sum == 0; sum = 1) {
        seen = loop_values[1][0];
    }
    return seen == 9 ? 0 : 5;
}
