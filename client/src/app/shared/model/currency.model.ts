export interface ICurrency {
  id?: string;
  code?: string;
  name?: string;
  symbol?: string | null;
  decimalPlaces?: number;
  exchangeRate?: number;
  active?: boolean;
}

export const defaultValue: Readonly<ICurrency> = {
  active: false,
};
