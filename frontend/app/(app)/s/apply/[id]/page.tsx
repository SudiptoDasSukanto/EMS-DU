'use client';
import { StudentApply } from '@/components/views/hall-student';

export default function Page({ params }: { params: any }) {
  return <StudentApply id={params.id} />;
}
