import type { pl } from './pl';

type Widen<T> = { [K in keyof T]: T[K] extends string ? string : Widen<T[K]> };

/** Translation shape derived from the Polish source. */
export type Messages = Widen<typeof pl>;
