import dayjs from 'dayjs';

import { ICategory } from 'app/shared/model/category.model';
import { IEvent } from 'app/shared/model/event.model';
import { IUser } from 'app/shared/model/user.model';
import { IWallet } from 'app/shared/model/wallet.model';

export interface ITransaction {
  id?: string;
  note?: string | null;
  amount?: number;
  transactionDate?: dayjs.Dayjs;
  currencyCode?: string | null;
  excludeReport?: boolean;
  transactionType?: string;
  transferGroupId?: string | null;
  category?: ICategory | null;
  wallet?: IWallet | null;
  event?: IEvent | null;
  owner?: IUser | null;
}

export const defaultValue: Readonly<ITransaction> = {
  excludeReport: false,
};
