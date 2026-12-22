void *memcpy(void *destination, const void *source, unsigned long int count);
int memcmp(const void *left, const void *right, unsigned long int count);
void *memset(void *destination, int value, unsigned long int count);

int main(void) {
    int integers[2][2] = {{1, 2}, {3, 4}};
    int integer_copy[2][2] = {{0}};
    int (*integer_row)[2] = integers + 1;
    int (*integer_output)[2] = integer_copy + 1;
    if (memcpy(integer_output, integer_row, sizeof(integers[0])) != integer_output) return 1;
    if (integer_copy[1][0] != 3 || integer_copy[1][1] != 4) return 2;
    if (memcmp(integer_output, integer_row, sizeof(integers[0])) != 0) return 3;
    if (memset(integer_row, 0, sizeof(integers[0])) != integer_row) return 4;
    if (integers[1][0] != 0 || integers[1][1] != 0) return 5;

    char characters[2][2] = {{1, 2}, {3, 4}};
    char character_copy[2][2] = {{0}};
    char (*character_row)[2] = characters;
    char (*character_output)[2] = character_copy;
    if (memcpy(character_output, character_row, sizeof(characters[0])) != character_output) return 6;
    if (character_copy[0][0] != 1 || character_copy[0][1] != 2) return 7;

    _Bool bits[2][2] = {{0, 1}, {1, 0}};
    _Bool bit_copy[2][2] = {{0}};
    _Bool (*bit_row)[2] = bits + 1;
    _Bool (*bit_output)[2] = bit_copy + 1;
    if (memcpy(bit_output, bit_row, sizeof(bits[0])) != bit_output) return 8;
    if (bit_copy[1][0] != 1 || bit_copy[1][1] != 0) return 9;
    if (memset(bit_row, 0, sizeof(bits[0])) != bit_row) return 10;
    if (bits[1][0] != 0 || bits[1][1] != 0) return 11;

    double doubles[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
    double double_copy[2][2] = {{0.0}};
    double (*double_row)[2] = doubles + 1;
    double (*double_output)[2] = double_copy + 1;
    if (memcpy(double_output, double_row, sizeof(doubles[0])) != double_output) return 12;
    if (double_copy[1][0] != 3.0 || double_copy[1][1] != 4.0) return 13;
    return 0;
}
