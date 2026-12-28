int values[2][2] = {{1, 2}, {3, 4}};
int static_values[2][2] = {{1, 2}, {3, 4}};
int (*file_first)[2] = values, (*file_second)[2] = values + 1;

int main(void) {
    static int (*static_first)[2] = static_values, (*static_second)[2] = static_values + 1;
    int (*uninitialized)[2], (*second)[2] = values + 1;
    int marker = 0;
    uninitialized = values;
    second = uninitialized + 1;
    if (file_second[0][1] != 4 || static_second[0][1] != 4) return 1;
    if (sizeof(uninitialized[0]) != 2 * sizeof(int)) return 2;
    if (sizeof(second[0][0]) != sizeof(int)) return 3;
    for (int (*first)[2] = values, (*next)[2] = first + 1;
         sizeof(first[0]) == 2 * sizeof(int) && marker == 0; ) {
        static_first[0][0] = 5;
        if (static_values[0][0] != 5 || values[0][0] != 1) return 4;
        return first[0][0] + next[0][1] + (next - first) + marker;
    }
    return 5;
}
