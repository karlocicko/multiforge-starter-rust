import { Input, Select } from '@cloudflare/kumo';
import { useState } from 'react';

export type RedirectRow = {
    id: number;
    from_path: string;
    to_path: string;
    status_code: number;
};

const statuses = [
    { value: '301', label: '301 Permanent' },
    { value: '302', label: '302 Temporary' },
    { value: '307', label: '307 Temporary' },
    { value: '308', label: '308 Permanent' },
];

type Props = {
    redirect?: RedirectRow;
    errors: Partial<Record<string, string>>;
};

/** The redirect inputs shared by the create dialog and the edit page. */
export default function RedirectFields({ redirect, errors }: Props) {
    const [status, setStatus] = useState(String(redirect?.status_code ?? 301));

    return (
        <>
            <Input
                label="From path"
                name="from_path"
                required
                defaultValue={redirect?.from_path}
                placeholder="/old-path"
                description="Paths and full URLs are both fine; only the path is kept."
                error={errors.from_path}
            />
            <Input
                label="To path"
                name="to_path"
                required
                defaultValue={redirect?.to_path}
                placeholder="/new-path"
                error={errors.to_path}
            />
            <Select
                label="Status code"
                value={status}
                onValueChange={(value) => setStatus(String(value))}
                renderValue={(value) => statuses.find((item) => item.value === value)?.label}
                error={errors.status_code}
            >
                {statuses.map((item) => (
                    <Select.Option key={item.value} value={item.value}>
                        {item.label}
                    </Select.Option>
                ))}
            </Select>
            <input type="hidden" name="status_code" value={status} />
        </>
    );
}
