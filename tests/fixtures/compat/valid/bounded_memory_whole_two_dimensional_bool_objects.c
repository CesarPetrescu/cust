void *memcpy(void *destination, const void *source, unsigned long int count);
void *memmove(void *destination, const void *source, unsigned long int count);
int memcmp(const void *left, const void *right, unsigned long int count);
void *memset(void *destination, int value, unsigned long int count);
void *memchr(const void *source, int value, unsigned long int count);

int main(void) {
    _Bool source[2][2] = {{0, 1}, {1, 0}};
    _Bool destination[2][2] = {{1}};

    if (memcpy(destination, source, sizeof(source)) != destination) return 1;
    if (memcmp(destination, source, sizeof(source)) != 0) return 2;
    if (memmove(destination, source, sizeof(source)) != destination) return 3;
    if (memset(destination, 0, sizeof(destination)) != destination) return 4;
    if (destination[0][0] || destination[0][1] ||
        destination[1][0] || destination[1][1]) return 5;
    if (memchr(source, 1, sizeof(source)) == 0) return 6;

    _Bool (*row)[2] = memset(destination, 0, sizeof(destination));
    row[1][1] = 1;
    if (!destination[1][1] || !row[1][1]) return 7;
    return 0;
}
