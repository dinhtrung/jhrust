import React from 'react';
import { Translate } from 'react-jhipster'; // eslint-disable-line

import MenuItem from 'app/shared/layout/menus/menu-item'; // eslint-disable-line

const EntitiesMenu = () => {
  return (
    <>
      {/* prettier-ignore */}
      <MenuItem icon="asterisk" to="/currency">
        <Translate contentKey="global.menu.entities.currency" />
      </MenuItem>
      <MenuItem icon="asterisk" to="/wallet">
        <Translate contentKey="global.menu.entities.wallet" />
      </MenuItem>
      <MenuItem icon="asterisk" to="/category">
        <Translate contentKey="global.menu.entities.category" />
      </MenuItem>
      <MenuItem icon="asterisk" to="/event">
        <Translate contentKey="global.menu.entities.event" />
      </MenuItem>
      <MenuItem icon="asterisk" to="/transaction">
        <Translate contentKey="global.menu.entities.transaction" />
      </MenuItem>
      <MenuItem icon="asterisk" to="/budget">
        <Translate contentKey="global.menu.entities.budget" />
      </MenuItem>
      <MenuItem icon="asterisk" to="/recurring-transaction">
        <Translate contentKey="global.menu.entities.recurringTransaction" />
      </MenuItem>
      {/* jhipster-needle-add-entity-to-menu - JHipster will add entities to the menu here */}
    </>
  );
};

export default EntitiesMenu;
