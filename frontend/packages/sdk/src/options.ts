import type { ApiOptions } from "@polkadot/api/types";
import type { RegistryTypes } from "@polkadot/types/types";
import { TypeRegistry } from "@polkadot/types";

import { typeDefinitions } from '@polkadot/types';
import SubstrateLookupTypes from '@polkadot/types-augment/lookup/substrate';
import { types } from './lib/types';

export const nexisRegistryTypes = { ...types, ...typeDefinitions, ...SubstrateLookupTypes } as unknown as RegistryTypes

export const nexisTypes = new TypeRegistry()

nexisTypes.register(nexisRegistryTypes)


export function options(options: ApiOptions = {}): ApiOptions {
  return {
    ...options,
    types: {
      ...nexisRegistryTypes,
      ...options.types || {},
    } as unknown as ApiOptions['types'],
  }
}

