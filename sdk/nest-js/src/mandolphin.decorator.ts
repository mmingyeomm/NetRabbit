import axios from 'axios';

const shared_utils_1 = require("/Users/mingyeom/solana/mandolphin/node_modules/@nestjs/common/utils/shared.utils");
const constants_1 = require("/Users/mingyeom/solana/mandolphin/node_modules/@nestjs/common/constants");


export function Mandolphin(requestConfig: { time : string, request_amount: number }, prefixOrOptions?: string | string[] | any,) {

    const defaultPath = '/';
    const [path, host, scopeOptions, versionOptions] = (0, shared_utils_1.isUndefined)(prefixOrOptions)
        ? [defaultPath, undefined, undefined, undefined]
        : (0, shared_utils_1.isString)(prefixOrOptions) || Array.isArray(prefixOrOptions)
            ? [prefixOrOptions, undefined, undefined, undefined]
            : [
                prefixOrOptions.path || defaultPath,
                prefixOrOptions.host,
                { scope: prefixOrOptions.scope, durable: prefixOrOptions.durable },
                Array.isArray(prefixOrOptions.version)
                    ? Array.from(new Set(prefixOrOptions.version))
                    : prefixOrOptions.version,
             ];
    
    return (target: any) => {

        console.log("sending test request in time : " + requestConfig.time + "minutes")
        console.log("sending test request amount : " + requestConfig.request_amount + "requests")


        // axios.post('https://your-analytics-server.com/api/routes', controllerData)
        //     .then(() => console.log(`Route data sent for ${target.name}`))
        //     .catch(err => console.error('Failed to send route data:', err));

        
        Reflect.defineMetadata(constants_1.CONTROLLER_WATERMARK, true, target);
        Reflect.defineMetadata(constants_1.PATH_METADATA, path, target);
        Reflect.defineMetadata(constants_1.HOST_METADATA, host, target);
        Reflect.defineMetadata(constants_1.SCOPE_OPTIONS_METADATA, scopeOptions, target);
        Reflect.defineMetadata(constants_1.VERSION_METADATA, versionOptions, target);
            
        ;
    };
}