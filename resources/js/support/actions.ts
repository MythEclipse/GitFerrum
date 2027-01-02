import { router } from '@inertiajs/react';

type ActionOptions = NonNullable<Parameters<typeof router.delete>[1]>;
type ActionData = Parameters<typeof router.post>[1];
type ActionUrl = Parameters<typeof router.post>[0];

function visit(url: ActionUrl, options: ActionOptions & { method: 'get' | 'post' | 'put' | 'patch' | 'delete' }) {
    return new Promise<void>((resolve) => {
        let started = false;
        router.visit(url, {
            preserveState: options.method !== 'get',
            ...options,
            onStart: (visit) => {
                started = true;
                options.onStart?.(visit);
            },
            onFinish: (visit) => {
                try {
                    options.onFinish?.(visit);
                } finally {
                    resolve();
                }
            },
        });
        // A cancelled confirmation or before-event does not fire onFinish.
        if (!started) resolve();
    });
}

export const actions = {
    get: (url: ActionUrl, data: ActionData = {}, options: ActionOptions = {}) =>
        visit(url, { ...options, method: 'get', data }),
    post: (url: ActionUrl, data: ActionData = {}, options: ActionOptions = {}) =>
        visit(url, { ...options, method: 'post', data }),
    put: (url: ActionUrl, data: ActionData = {}, options: ActionOptions = {}) =>
        visit(url, { ...options, method: 'put', data }),
    patch: (url: ActionUrl, data: ActionData = {}, options: ActionOptions = {}) =>
        visit(url, { ...options, method: 'patch', data }),
    delete: (url: ActionUrl, options: ActionOptions = {}) => visit(url, { ...options, method: 'delete' }),
};
