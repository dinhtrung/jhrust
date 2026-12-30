export interface ICategory {
  id?: string;
  name?: string;
  categoryType?: string;
  icon?: string | null;
  color?: string | null;
  sortOrder?: number | null;
  archived?: boolean;
}

export const defaultValue: Readonly<ICategory> = {
  archived: false,
};
