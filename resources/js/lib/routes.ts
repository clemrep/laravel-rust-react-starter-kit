import type { Method } from '@inertiajs/core';

export type RouteDefinition<M extends Method = Method> = {
    url: string;
    method: M;
};

export type RouteFormDefinition<M extends Method = Method> = {
    action: string;
    method: M;
};

export type Route<M extends Method = Method> = {
    (): RouteDefinition<M>;
    url: () => string;
    form: () => RouteFormDefinition<M>;
};

/**
 * Declares a server route with the same shape as Wayfinder's generated helpers,
 * so `<Link href={route()}>` and `<Form {...route.form()}>` work the same way.
 * Keep each URL in sync with `src/routes/web.rs`.
 */
export function route<M extends Method>(method: M, url: string): Route<M> {
    return Object.assign(() => ({ url, method }), {
        url: () => url,
        form: () => ({ action: url, method }),
    });
}
