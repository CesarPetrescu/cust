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
    struct Outer source = {{{{1, 2}, {3, 4}}}};
    struct Outer destination = {{{{0}}}};
    struct Outer moved = {{{{0}}}};
    struct Ints *pointer = &destination.inner;

    if (memcpy(pointer->values, source.inner.values,
               sizeof(source.inner.values)) != pointer->values) return 1;
    if (pointer->values[1][1] != 4) return 2;
    if (memcmp(pointer->values, source.inner.values,
               sizeof(source.inner.values)) != 0) return 3;
    if (memmove(moved.inner.values, pointer->values,
                sizeof(moved.inner.values)) != moved.inner.values) return 4;
    if (moved.inner.values[0][0] != 1 || moved.inner.values[1][0] != 3) return 5;
    if (memset(pointer->values, 0, sizeof(pointer->values)) != pointer->values) return 6;
    if (memchr(pointer->values, 0, sizeof(pointer->values)) == 0) return 7;

    return pointer->values[0][0] != 0 || pointer->values[1][1] != 0;
}
