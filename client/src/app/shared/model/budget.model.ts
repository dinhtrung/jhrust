import dayjs from 'dayjs';

import { ICategory } from 'app/shared/model/category.model';
import { IUser } from 'app/shared/model/user.model';
import { IWallet } from 'app/shared/model/wallet.model';

export interface IBudget {
  id?: string;
  name?: string;
  amount?: number;
  budgetPeriod?: string;
  startDate?: dayjs.Dayjs;
  endDate?: dayjs.Dayjs | null;
  alertThresholdPercent?: number | null;
  notifyEnabled?: boolean;
  category?: ICategory;
  wallet?: IWallet | null;
  owner?: IUser | null;
}

export const defaultValue: Readonly<IBudget> = {
  notifyEnabled: false,
};
