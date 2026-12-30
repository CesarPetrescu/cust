void *memset(void *, int, unsigned long int);
struct Holder { int values[2][2]; };
int main(void) {
    struct Holder holders[1] = {{{{1, 2}, {3, 4}}}};
    struct Holder holder = {{{1, 2}, {3, 4}}};
    struct Holder *slot = &holder;
    (void)memset(holders[0].values + 1, 0, sizeof(holders[0].values[0]));
    if (holders[0].values[0][0] != 1 || holders[0].values[1][0] != 0) return 1;
    (void)memset(slot->values + 1, 0, sizeof(slot->values[0]));
    if (holder.values[0][0] != 1 || holder.values[1][0] != 0) return 2;
    holder.values[1][0] = 3;
    holder.values[1][1] = 4;
    (void)memset(1 + holder.values, 0, sizeof(holder.values[0]));
    if (holder.values[0][0] != 1 || holder.values[1][0] != 0 || holder.values[1][1] != 0) return 3;
    holder.values[1][0] = 5;
    holder.values[1][1] = 6;
    (void)memset(holder.values[1], 0, sizeof(holder.values[0]));
    return holder.values[0][0] != 1 || holder.values[1][0] != 0 || holder.values[1][1] != 0;
}
