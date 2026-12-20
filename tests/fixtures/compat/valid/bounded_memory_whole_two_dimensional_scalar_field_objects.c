void *memcpy(void *destination, const void *source, unsigned long int count);
void *memmove(void *destination, const void *source, unsigned long int count);
int memcmp(const void *left, const void *right, unsigned long int count);
void *memset(void *destination, int value, unsigned long int count);
void *memchr(const void *source, int value, unsigned long int count);

struct Chars {
    char values[2][2];
};

struct Reals {
    double values[2][2];
};

struct CharPair {
    char left[2][2];
    char right[2][2];
};

struct RealPair {
    double left[2][2];
    double right[2][2];
};

int main(void) {
    const struct Chars char_source = {{{'a', 'b'}, {'c', 'd'}}};
    struct Chars char_destination = {{{0}}};
    if (memcpy(char_destination.values, char_source.values,
               sizeof(char_source.values)) != char_destination.values) return 1;
    if (memcmp(char_destination.values, char_source.values,
               sizeof(char_source.values)) != 0) return 2;
    if (memmove(char_destination.values, char_source.values,
                sizeof(char_source.values)) != char_destination.values) return 3;
    if (memset(char_destination.values, 0, sizeof(char_destination.values)) !=
        char_destination.values) return 4;
    if (char_destination.values[0][0] != 0 || char_destination.values[1][1] != 0) return 5;
    if (memchr(char_source.values, 'd', sizeof(char_source.values)) == 0) return 6;

    const struct Reals real_source = {{{1.0, 2.0}, {3.0, 4.0}}};
    struct Reals real_destination = {{{0.0}}};
    if (memcpy(real_destination.values, real_source.values,
               sizeof(real_source.values)) != real_destination.values) return 7;
    if (memcmp(real_destination.values, real_source.values,
               sizeof(real_source.values)) != 0) return 8;
    if (memmove(real_destination.values, real_source.values,
                sizeof(real_source.values)) != real_destination.values) return 9;
    if (memset(real_destination.values, 0, sizeof(real_destination.values)) !=
        real_destination.values) return 10;
    if (memchr(real_destination.values, 0, sizeof(real_destination.values)) == 0) return 11;
    if (memmove(real_destination.values, real_source.values,
                sizeof(real_source.values)) != real_destination.values) return 12;
    if (memcmp(real_destination.values, real_source.values,
               sizeof(real_source.values)) != 0) return 13;

    struct CharPair char_pair = {
        {{'a', 'b'}, {'c', 'd'}}, {{'e', 'f'}, {'g', 'h'}}
    };
    memcpy(char_pair.right, char_pair.left, sizeof(char_pair.left));
    if (char_pair.right[1][1] != 'd' || char_pair.left[1][1] != 'd') return 14;

    struct RealPair real_pair = {
        {{1.0, 2.0}, {3.0, 4.0}}, {{5.0, 6.0}, {7.0, 8.0}}
    };
    memcpy(real_pair.right, real_pair.left, sizeof(real_pair.left));
    return real_pair.right[1][1] == 4.0 && real_pair.left[1][1] == 4.0 ? 0 : 15;
}
