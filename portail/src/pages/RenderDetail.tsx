import { useParams } from 'react-router-dom';
import { RenderDetailContent } from '@features/renders/components/RenderDetailContent';
export default function RenderDetail() { const { id = '' } = useParams(); return <RenderDetailContent key={id} id={id} />; }
