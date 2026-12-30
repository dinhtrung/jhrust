import dayjs from 'dayjs';

import { ICategory } from 'app/shared/model/category.model';
import { IUser } from 'app/shared/model/user.model';
import { IWallet } from 'app/shared/model/wallet.model';

export interface IRecurringTransaction {
  id?: string;
  name?: string;
  amount?: number;
  frequency?: string;
  intervalCount?: number;
  nextRunDate?: dayjs.Dayjs;
  active?: boolean;
  note?: string | null;
  category?: ICategory;
  wallet?: IWallet;
  owner?: IUser | null;
}

export const defaultValue: Readonly<IRecurringTransaction> = {
  active: false,
};
