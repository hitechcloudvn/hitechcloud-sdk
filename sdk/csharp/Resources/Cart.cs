using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Cart : BaseResource
{
    public Cart(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> CategoriesAsync()
    {
        return await Http.GetAsync("/category");
    }

    public async Task<Dictionary<string, object?>> ProductsAsync(int categoryId)
    {
        return await Http.GetAsync(string.Format("/category/{0}/product", categoryId));
    }

    public async Task<Dictionary<string, object?>> OrderInfoAsync(int productId)
    {
        return await Http.GetAsync(string.Format("/order/{0}", productId));
    }

    public async Task<Dictionary<string, object?>> CreateOrderAsync(int productId, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/order/{0}", productId), data);
    }

    public async Task<Dictionary<string, object?>> CheckoutAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/order", data);
    }

    public async Task<Dictionary<string, object?>> QuoteAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/quote", data);
    }
}
