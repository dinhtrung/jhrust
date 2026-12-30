import { IUser } from 'app/shared/model/user.model';

export interface IWallet {
  id?: string;
  name?: string;
  walletType?: string;
  currencyCode?: string;
  initialBalance?: number | null;
  currentBalance?: number | null;
  creditLimit?: number | null;
  statementDay?: number | null;
  paymentDueDay?: number | null;
  icon?: string | null;
  color?: string | null;
  excludeFromReport?: boolean;
  archived?: boolean;
  owner?: IUser | null;
}

export const defaultValue: Readonly<IWallet> = {
  excludeFromReport: false,
  archived: false,
};
