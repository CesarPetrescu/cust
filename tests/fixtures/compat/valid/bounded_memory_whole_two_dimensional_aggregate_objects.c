void *memcpy(void *, const void *, unsigned long int);
void *memmove(void *, const void *, unsigned long int);
int memcmp(const void *, const void *, unsigned long int);
void *memset(void *, int, unsigned long int);
void *memchr(const void *, int, unsigned long int);

struct Pair {
    int x;
    int y;
};

union Number {
    int x;
    int y;
};

int main(void) {
    struct Pair source[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair destination[2][2] = {{{0}}};

    if (memcpy(&destination, &source, sizeof(source)) != &destination[0][0]) return 1;
    if (destination[0][0].x != 1 || destination[0][1].y != 4) return 2;
    if (destination[1][0].x != 5 || destination[1][1].y != 8) return 3;
    if (memcmp(&destination, &source, sizeof(source)) != 0) return 4;
    if (memmove(&destination, &destination, sizeof(destination)) != &destination[0][0]) return 5;
    if (memset(&destination, 0, sizeof(destination)) != &destination[0][0]) return 6;
    if (destination[0][0].x != 0 || destination[1][1].y != 0) return 7;
    if (memchr(&destination, 0, sizeof(destination)) != &destination[0][0]) return 8;
    if (memchr(&destination, 255, 0) != 0) return 9;

    if (sizeof(memcpy(&destination, &source, sizeof(source))) != sizeof(void *)) return 10;
    if (destination[0][0].x != 0 || destination[1][1].y != 0) return 11;

    union Number source_numbers[2][2] = {{{1}}, {{2}}};
    union Number destination_numbers[2][2] = {{{0}}};
    if (memcpy(&destination_numbers, &source_numbers, sizeof(source_numbers)) !=
        &destination_numbers[0][0]) return 12;
    if (memcmp(&destination_numbers, &source_numbers, sizeof(source_numbers)) != 0) return 13;
    if (destination_numbers[1][0].x != 2) return 14;
    if (memset(&destination_numbers, 0, sizeof(destination_numbers)) !=
        &destination_numbers[0][0]) return 15;
    if (destination_numbers[0][0].x != 0 || destination_numbers[1][0].x != 0) return 16;
    return 0;
}
