import { useParams } from 'react-router-dom';
import { FilmDetailContent } from '@features/films/components/FilmDetailContent';
export default function FilmDetail() { const { id = '' } = useParams(); return <FilmDetailContent key={id} id={id} />; }
