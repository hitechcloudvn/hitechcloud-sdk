using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class LocationV2 : BaseResource
{
    public LocationV2(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> CountriesAsync()
    {
        return await Http.GetAsync("/location_v2/countries");
    }

    public async Task<Dictionary<string, object?>> StatesAsync(string code)
    {
        return await Http.GetAsync(string.Format("/location_v2/{0}/state", code));
    }

    public async Task<Dictionary<string, object?>> CitiesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/location_v2/state/{0}/city", id));
    }

    public async Task<Dictionary<string, object?>> CityByNameAsync(string name)
    {
        return await Http.GetAsync(string.Format("/location_v2/state/city/{0}", name));
    }
}
