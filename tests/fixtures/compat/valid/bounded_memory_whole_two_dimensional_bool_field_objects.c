void *memcpy(void *destination, const void *source, unsigned long int count);
void *memmove(void *destination, const void *source, unsigned long int count);
int memcmp(const void *left, const void *right, unsigned long int count);
void *memset(void *destination, int value, unsigned long int count);
void *memchr(const void *source, int value, unsigned long int count);

struct Flags {
    _Bool values[2][2];
};

struct FlagPair {
    _Bool left[2][2];
    _Bool right[2][2];
};

int main(void) {
    const struct Flags source = {{{0, 1}, {1, 0}}};
    struct Flags destination = {{{1}}};

    if (memcpy(destination.values, source.values,
               sizeof(source.values)) != destination.values) return 1;
    if (memcmp(destination.values, source.values,
               sizeof(source.values)) != 0) return 2;
    if (memmove(destination.values, source.values,
                sizeof(source.values)) != destination.values) return 3;
    if (memset(destination.values, 0, sizeof(destination.values)) !=
        destination.values) return 4;
    if (destination.values[0][0] || destination.values[0][1] ||
        destination.values[1][0] || destination.values[1][1]) return 5;
    if (memchr(source.values, 1, sizeof(source.values)) == 0) return 6;
    if (memchr(destination.values, 0, sizeof(destination.values)) == 0) return 7;

    struct FlagPair pair = {
        {{0, 1}, {1, 0}}, {{1, 1}, {1, 1}}
    };
    memcpy(pair.right, pair.left, sizeof(pair.left));
    if (pair.right[0][0] || !pair.right[0][1] ||
        !pair.right[1][0] || pair.right[1][1]) return 8;
    if (!pair.left[0][1] || pair.left[1][1]) return 9;

    return 0;
}
