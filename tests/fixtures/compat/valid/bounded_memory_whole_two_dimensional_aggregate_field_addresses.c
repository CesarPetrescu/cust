void *memset(void *, int, unsigned long int);
void *memcpy(void *, const void *, unsigned long int);
void *memmove(void *, const void *, unsigned long int);
int memcmp(const void *, const void *, unsigned long int);
void *memchr(const void *, int, unsigned long int);

struct Holder {
    char source[2][2];
    char copied[2][2];
    char moved[2][2];
    char compared[2][2];
};

struct Inner {
    char values[2][2];
};

struct Outer {
    struct Inner inner;
};

int main(void) {
    struct Holder holder = {{{1, 2}, {3, 4}}, {{0}}, {{0}}, {{1, 2}, {3, 4}}};
    struct Inner holders[2] = {{{{0}}}};
    struct Outer outer = {{{{0}}}};

    (void)memset(&holder.copied, 0, sizeof(holder.copied));
    if (holder.copied[0][0] != 0 || holder.copied[1][1] != 0) return 1;
    if (memcpy(&holder.copied, &holder.source, sizeof(holder.source)) != &holder.copied) return 2;
    if (holder.copied[0][1] != 2 || holder.copied[1][0] != 3) return 3;
    if (memmove(&holder.moved, &holder.source, sizeof(holder.source)) != &holder.moved) return 4;
    if (holder.moved[0][1] != 2 || holder.moved[1][0] != 3) return 5;
    if (memcmp(&holder.compared, &holder.source, sizeof(holder.source)) != 0) return 6;
    if (memchr(&holder.source, 2, sizeof(holder.source)) == 0) return 7;

    (void)memset(&holders[1].values, 65, sizeof(holders[1].values));
    if (holders[0].values[0][0] != 0 || holders[1].values[1][1] != 65) return 8;

    (void)memset(&outer.inner.values, 65, sizeof(outer.inner.values));
    return outer.inner.values[1][1] == 65 ? 0 : 9;
}
