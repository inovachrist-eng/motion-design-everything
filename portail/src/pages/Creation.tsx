import { useParams } from 'react-router-dom';
import { CreationContent } from '@features/creations/components/CreationContent';
export default function Creation() { const { id = '' } = useParams(); return <CreationContent key={id} id={id} />; }
