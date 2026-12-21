import { useLocalSearchParams } from 'expo-router';

import { PhoneType } from '../../screens/Roots';

export default function Screen() {
  const { type } = useLocalSearchParams<{ type?: string }>();
  return <PhoneType type={type ?? ''} />;
}
