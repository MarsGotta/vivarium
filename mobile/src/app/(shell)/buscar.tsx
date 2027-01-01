import { Search } from '../../features/search/Search';
import { HealthAsked } from '../../features/story/Health';

export default function Buscar() {
  return <Search health={(onClose) => <HealthAsked onClose={onClose} />} />;
}
