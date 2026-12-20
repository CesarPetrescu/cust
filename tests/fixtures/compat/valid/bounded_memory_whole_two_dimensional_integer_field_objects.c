void *memcpy(void *, const void *, unsigned long int);
void *memmove(void *, const void *, unsigned long int);
void *memset(void *, int, unsigned long int);
int memcmp(const void *, const void *, unsigned long int);
void *memchr(const void *, int, unsigned long int);

struct Box { int values[2][2]; };
struct Pair { int left[2][2]; int right[2][2]; };

int main(void) {
    const struct Box source = {{{1, 2}, {3, 4}}};
    struct Box destination = {{{0}}};

    memcpy(destination.values, source.values, sizeof(source.values));
    if (destination.values[0][1] != 2 || destination.values[1][0] != 3) return 1;

    memmove(destination.values, source.values, sizeof(source.values));
    if (memcmp(destination.values, source.values, sizeof(source.values)) != 0) return 2;

    memset(destination.values, 0, sizeof(destination.values));
    if (destination.values[0][0] != 0 || destination.values[1][1] != 0) return 3;
    if (memchr(destination.values, 0, sizeof(destination.values)) == 0) return 4;

    struct Pair pair = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    memcpy(pair.right, pair.left, sizeof(pair.left));
    if (pair.right[0][0] != 1 || pair.right[1][1] != 4) return 5;

    return 0;
}
