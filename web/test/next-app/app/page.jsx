'use client';

import { useEffect, useState } from 'react';
import init, { OlmAccount } from 'open-vodozemac';

// Loads the WebAssembly module in the browser and shows a new account's key.
export default function Page() {
  const [identityKey, setIdentityKey] = useState('');

  useEffect(() => {
    init().then(() => setIdentityKey(new OlmAccount().identityKeys().curve25519));
  }, []);

  return <p>{identityKey}</p>;
}
