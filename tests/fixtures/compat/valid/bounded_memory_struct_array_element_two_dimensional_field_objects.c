void *memcpy(void *destination, const void *source, unsigned long int count);
void *memmove(void *destination, const void *source, unsigned long int count);
int memcmp(const void *left, const void *right, unsigned long int count);
void *memset(void *destination, int value, unsigned long int count);
void *memchr(const void *source, int value, unsigned long int count);

struct Ints {
    int values[2][2];
};

struct Outer {
    struct Ints inner;
};

int main(void) {
    struct Ints source[2] = {{{{1, 2}, {3, 4}}}, {{{0}}}};
    struct Ints destination[2] = {{{{0}}}, {{{0}}}};
    struct Outer moved[2] = {{{{{0}}}}, {{{{0}}}}};

    if (memcpy(destination[0].values, source[0].values,
               sizeof(source[0].values)) != destination[0].values) return 1;
    if (destination[0].values[1][1] != 4 || destination[1].values[0][0] != 0) return 2;
    if (memcmp(destination[0].values, source[0].values,
               sizeof(source[0].values)) != 0) return 3;
    if (memmove(moved[0].inner.values, destination[0].values,
                sizeof(moved[0].inner.values)) != moved[0].inner.values) return 4;
    if (moved[0].inner.values[0][0] != 1 || moved[0].inner.values[1][0] != 3) return 5;
    if (memset(destination[0].values, 0, sizeof(destination[0].values)) !=
        destination[0].values) return 6;
    if (memchr(destination[0].values, 0, sizeof(destination[0].values)) == 0) return 7;

    return destination[0].values[0][0] != 0 || moved[0].inner.values[0][0] != 1;
}
