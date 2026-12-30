import dayjs from 'dayjs';

export interface IEvent {
  id?: string;
  name?: string;
  startDate?: dayjs.Dayjs | null;
  endDate?: dayjs.Dayjs | null;
  note?: string | null;
}

export const defaultValue: Readonly<IEvent> = {};
