declare function pair(): LuaTuple<[number, number]>;

export const copy = (list: ReadonlyArray<number>) => [...list];
export const added = (list: ReadonlyArray<number>, item: number) => [...list, item];
export const joined = (list: ReadonlyArray<number>, others: ReadonlyArray<number>) => [...list, ...others, 1];
export const inFront = (list: ReadonlyArray<number>, item: number) => [item, ...list];
export const fromTuple = () => [...pair()];
export const fromTupleAnd = () => [...pair(), 3];
export const written = () => [...[1, 2], 3];
export const beforeAChange = (list: Array<number>) => print([...list], list.push(1), [...list, list.push(2)]);
